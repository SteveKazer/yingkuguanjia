pub mod db;
pub mod models;
pub mod commands;
pub mod scanner;
pub mod engine;
pub mod utils;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            // 初始化数据库
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("无法获取应用数据目录");

            std::fs::create_dir_all(&app_data_dir).expect("无法创建应用数据目录");

            let db_path = app_data_dir.join("yingkuguanjia.db");
            let db = db::Database::open(&db_path).expect("无法打开数据库");

            // 迁移数据库
            db::migrate(&db).expect("数据库迁移失败");

            app.manage(db);

            // 创建系统托盘
            #[cfg(desktop)]
            {
                use tauri::tray::TrayIconBuilder;
                use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};

                let show = MenuItem::with_id(app, "show", "显示主窗口", true, None::<&str>)?;
                let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
                let sep = PredefinedMenuItem::separator(app)?;
                let menu = Menu::with_items(app, &[&show, &sep, &quit])?;

                let _tray = TrayIconBuilder::new()
                    .icon(app.default_window_icon().unwrap().clone())
                    .tooltip("影库管家")
                    .menu(&menu)
                    .show_menu_on_left_click(false)
                    .on_menu_event(|app, event| match event.id.as_ref() {
                        "show" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                        "quit" => {
                            app.exit(0);
                        }
                        _ => {}
                    })
                    .build(app)?;
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // 媒体库
            commands::media::scan_media_library,
            commands::media::get_media_list,
            commands::media::get_media_detail,
            commands::media::delete_media,
            commands::media::move_media,
            commands::media::search_media,
            commands::media::get_media_stats,
            // 视频
            commands::video::get_video_list,
            commands::video::get_video_detail,
            commands::video::transcode_video,
            commands::video::generate_subtitle,
            commands::video::dedup_videos,
            commands::video::import_video,
            // 图片
            commands::image::get_image_list,
            commands::image::get_image_detail,
            commands::image::dedup_images,
            commands::image::import_image,
            commands::image::export_image,
            // 音乐
            commands::music::get_music_list,
            commands::music::get_music_detail,
            commands::music::import_music,
            // 文章/漫画/小说
            commands::article::get_article_list,
            commands::article::get_article_detail,
            commands::article::import_article,
            commands::novel::get_novel_list,
            commands::novel::get_novel_detail,
            commands::novel::save_chapter,
            commands::novel::get_chapters,
            // 艺术家/画廊
            commands::artist::get_artist_list,
            commands::artist::get_artist_detail,
            commands::gallery::get_gallery_list,
            commands::gallery::get_gallery_detail,
            // 标签
            commands::tag::get_all_tags,
            commands::tag::create_tag,
            commands::tag::delete_tag,
            commands::tag::assign_tag,
            commands::tag::remove_tag,
            // 收藏/历史
            commands::favorites::get_favorites,
            commands::favorites::add_favorite,
            commands::favorites::remove_favorite,
            commands::history::get_history,
            commands::history::add_history,
            commands::history::clear_history,
            // 认证/配置/许可证
            commands::auth::login,
            commands::auth::register,
            commands::auth::get_current_user,
            commands::auth::logout,
            commands::config::get_config,
            commands::config::set_config,
            commands::license::check_license,
            commands::license::activate_license,
            commands::system::open_file,
            commands::system::open_folder,
            commands::system::get_app_version,
            commands::system::check_update,
        ])
        .run(tauri::generate_context!())
        .expect("运行应用时出错");
}
