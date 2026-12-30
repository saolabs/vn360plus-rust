//! Trang tài khoản `/users/profile` bằng view .sao gốc: tên hiển thị, email, đổi mật khẩu (JSON và form thường).
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn register(app: &Application, username: &str) -> TestResponse {
    let res = app
        .post("/dang-ky")
        .form([
            ("username", username),
            ("email", &format!("{username}@example.com")),
            ("password", "secret123"),
            ("display_name", username),
        ])
        .await;
    res.assert_redirect();
    res
}

#[laravel::test]
async fn trang_tai_khoan_doi_ten_email_mat_khau(app: Application) -> laravel::Result<()> {
    app.get("/users/profile")
        .header("accept", "application/json")
        .await
        .assert_unauthorized();
    let toi = register(&app, "tk_toi").await;
    register(&app, "tk_khac").await;

    let trang = app
        .get("/users/profile")
        .with_cookies_from(&toi)
        .header("accept", "text/html")
        .await;
    trang.assert_ok();
    assert!(trang.text().contains("data-server-rendered=\"true\"") && trang.text().contains("tk_toi@example.com"));

    // đổi tên + email (JSON)
    let ok = app
        .put("/users/profile")
        .with_cookies_from(&toi)
        .header("accept", "application/json")
        .form([("name", "Tôi Mới"), ("email", "Moi@Example.com")])
        .await;
    ok.assert_ok();
    let env = app
        .get("/users/profile")
        .with_cookies_from(&toi)
        .header("x-saola-client", "2")
        .await;
    env.assert_json_path("view", "web.modules.profile.account")
        .assert_json_path("data.user.name", "Tôi Mới")
        .assert_json_path("data.user.email", "moi@example.com")
        .assert_json_path("data.authUser.display_name", "Tôi Mới");

    // email trùng / sai → 422, không đổi
    app.put("/users/profile")
        .with_cookies_from(&toi)
        .header("accept", "application/json")
        .form([("email", "tk_khac@example.com")])
        .await
        .assert_status(422);
    app.put("/users/profile")
        .with_cookies_from(&toi)
        .header("accept", "application/json")
        .form([("email", "khong-phai-email")])
        .await
        .assert_status(422);
    app.put("/users/profile")
        .with_cookies_from(&toi)
        .header("accept", "application/json")
        .form([("name", "  ")])
        .await
        .assert_status(422);
    // form thường: chuyển hướng về trang kèm thông báo
    app.put("/users/profile")
        .with_cookies_from(&toi)
        .form([("name", "Tên Khác")])
        .await
        .assert_redirect_to("/users/profile");

    // mật khẩu: sai hiện tại / ngắn / không khớp / trùng cũ đều 422
    for (cur, new, confirm) in [
        ("sai-mat-khau", "mat-khau-moi-12345", "mat-khau-moi-12345"),
        ("secret123", "ngan", "ngan"),
        ("secret123", "mat-khau-moi-12345", "khac-xa-lam-123"),
        ("secret123", "secret123", "secret123"),
    ] {
        app.put("/users/password")
            .with_cookies_from(&toi)
            .header("accept", "application/json")
            .form([
                ("current_password", cur),
                ("password", new),
                ("password_confirmation", confirm),
            ])
            .await
            .assert_status(422);
    }
    app.put("/users/password")
        .with_cookies_from(&toi)
        .header("accept", "application/json")
        .form([
            ("current_password", "secret123"),
            ("password", "mat-khau-moi-12345"),
            ("password_confirmation", "mat-khau-moi-12345"),
        ])
        .await
        .assert_ok();
    app.post("/dang-nhap")
        .form([("login", "tk_toi"), ("password", "mat-khau-moi-12345")])
        .await
        .assert_redirect_to("/");
    Ok(())
}

/// Gửi như trình duyệt (`POST` + `_method`): lỗi và thông báo hiện ngay trên trang, ô đã gõ được giữ, mật khẩu thì không.
#[laravel::test]
async fn form_thuong_hien_loi_va_thong_bao_tren_trang(app: Application) -> laravel::Result<()> {
    let toi = register(&app, "tk_form").await;
    let trang = |res: &TestResponse| {
        app.get("/users/profile")
            .with_cookies_from(res)
            .header("accept", "text/html")
    };

    let sai_email = app
        .post("/users/profile")
        .with_cookies_from(&toi)
        .header("referer", "http://localhost/users/profile")
        .form([("_method", "PUT"), ("name", "Tên Đã Gõ"), ("email", "khong-phai-email")])
        .await;
    sai_email.assert_redirect_to("/users/profile");
    trang(&sai_email)
        .await
        .assert_ok()
        .assert_see("y360-alert-error")
        .assert_see("value=\"Tên Đã Gõ\"");

    let sai_mat_khau = app
        .post("/users/password")
        .with_cookies_from(&toi)
        .header("referer", "http://localhost/users/profile")
        .form([
            ("_method", "PUT"),
            ("current_password", "sai-mat-khau"),
            ("password", "mat-khau-moi-12345"),
            ("password_confirmation", "mat-khau-moi-12345"),
        ])
        .await;
    sai_mat_khau.assert_redirect_to("/users/profile");
    trang(&sai_mat_khau)
        .await
        .assert_ok()
        .assert_see("Mật khẩu hiện tại không đúng.")
        .assert_dont_see("mat-khau-moi-12345");

    let xong = app
        .post("/users/profile")
        .with_cookies_from(&toi)
        .header("referer", "http://localhost/users/profile")
        .form([
            ("_method", "PUT"),
            ("name", "Tên Khác"),
            ("email", "tk_form@example.com"),
        ])
        .await;
    xong.assert_redirect_to("/users/profile");
    trang(&xong)
        .await
        .assert_ok()
        .assert_see("data-flash=\"Đã cập nhật tài khoản.\"")
        .assert_see("value=\"Tên Khác\"")
        .assert_dont_see("y360-alert-error");
    Ok(())
}
