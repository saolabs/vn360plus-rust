import fs from 'node:fs';
import path from 'node:path';
import tailwindcss from '@tailwindcss/vite';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

// `.saola-admin` là symlink do scripts/link-admin.sh tạo (npm chạy nó trước dev/build/types:check).
const adminDir = path.resolve(import.meta.dirname, '.saola-admin/resources/saola/admin');
const adminReal = fs.realpathSync(adminDir);

export default defineConfig({
    lint: {
        // resources/js/saola: đầu ra của `saola compile`, kiểm bằng `npm run build:sao -- --check`.
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**', 'resources/js/saola/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
        // `String(unknown)` khi đọc dữ liệu khối của bài viết là có chủ ý.
        rules: { 'typescript/no-base-to-string': 'off' },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: [
            '**/*.md',
            'docs/**',
            'storage/**',
            'resources/views/**',
            'resources/js/saola/**',
            // Phục vụ nguyên văn, không qua Vite: CSS theme, và CSS mẫu của kho giao diện nhúng vào binary.
            'resources/saola/web/themes/*/assets/**',
            'resources/data/**',
        ],
    },
    resolve: {
        alias: {
            // Quy ước Saola: '@common' = lớp hệ thống dùng chung (_common), '@<context>' = từng context (app, web, admin…).
            '@common': path.resolve(import.meta.dirname, 'resources/saola/_common'),
            // Nguồn TS/CSS của khu quản trị nằm trong gói saola-admin (không chép vào project); view biên dịch bởi `saola compile`.
            // Một runtime client duy nhất: file của gói (ngoài project) phải nhận cùng bản với project.
            '@saolabs/client': path.resolve(import.meta.dirname, 'node_modules/@saolabs/client'),
            '@sao/admin': adminDir,
            '@admin': adminDir,
            '@sao': path.resolve(import.meta.dirname, 'resources/saola'),
            '@app': path.resolve(import.meta.dirname, 'resources/saola/app'),
            '@web': path.resolve(import.meta.dirname, 'resources/saola/web'),
        },
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: ['resources/saola/assets/css/app.css', 'resources/js/app.ts'],
            refresh: ['resources/views/**'],
            detectTls: false,
        }),
        tailwindcss(),
    ]),
    build: {
        rollupOptions: {
            preserveEntrySignatures: 'exports-only',
        },
    },
    server: {
        host: 'localhost',
        fs: { allow: [import.meta.dirname, adminReal] },
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
