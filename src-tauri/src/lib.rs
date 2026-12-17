use serde::Serialize;
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    Emitter, Manager, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_deep_link::DeepLinkExt;

#[derive(Clone, Serialize)]
struct NavigatePayload {
    page: Option<String>,
    path: Option<String>,
}

fn emit_navigate(app: &tauri::AppHandle, page: &str) {
    let _ = app.emit(
        "tidyflow://navigate",
        NavigatePayload {
            page: Some(page.to_string()),
            path: None,
        },
    );
}

fn emit_path(app: &tauri::AppHandle, path: &str) {
    let _ = app.emit(
        "tidyflow://navigate",
        NavigatePayload {
            page: None,
            path: Some(path.to_string()),
        },
    );
}

fn emit_logout(app: &tauri::AppHandle) {
    let _ = app.emit("tidyflow://logout", ());
}

fn app_url() -> String {
    // Prefer app root (not /login) so returning users keep their session.
    std::env::var("TIDYFLOW_DESKTOP_URL")
        .unwrap_or_else(|_| "https://app.tidyflowapp.com".into())
}

fn support_url() -> String {
    std::env::var("TIDYFLOW_SUPPORT_URL")
        .unwrap_or_else(|_| "https://app.tidyflowapp.com/support".into())
}

fn app_origin() -> String {
    std::env::var("TIDYFLOW_DESKTOP_ORIGIN")
        .unwrap_or_else(|_| "https://app.tidyflowapp.com".into())
}

fn focus_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Navigate the webview to a path on the live app (reliable deep-link handoff).
fn navigate_webview_to_path(app: &tauri::AppHandle, path: &str) {
    let origin = app_origin().trim_end_matches('/').to_string();
    let normalized = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    };
    let mut full = format!("{origin}{normalized}");
    if !full.contains("tf_desktop=") {
        full.push(if full.contains('?') { '&' } else { '?' });
        full.push_str("tf_desktop=1");
    }
    if let Some(w) = app.get_webview_window("main") {
        if let Ok(js) = serde_json::to_string(&full) {
            let _ = w.eval(&format!("window.location.assign({js})"));
        }
    }
    emit_path(app, &normalized);
}

/// Map tidyflow://… deep links → in-app navigate path/page.
fn handle_deep_link_url(app: &tauri::AppHandle, raw: &str) {
    let Ok(url) = url::Url::parse(raw) else {
        return;
    };

    focus_main(app);

    let host = url.host_str().unwrap_or("").to_lowercase();
    let path = url.path().trim_matches('/');
    let query_path = url
        .query_pairs()
        .find(|(k, _)| k == "path" || k == "url" || k == "to")
        .map(|(_, v)| v.to_string());

    // tidyflow://open?path=/acme/dashboard
    if host == "open" || path == "open" || (host.is_empty() && path.starts_with("open")) {
        if let Some(qp) = query_path {
            if qp.starts_with("http://") || qp.starts_with("https://") {
                if let Ok(abs) = url::Url::parse(&qp) {
                    navigate_webview_to_path(app, abs.path());
                    return;
                }
            }
            let normalized = if qp.starts_with('/') {
                qp
            } else {
                format!("/{qp}")
            };
            navigate_webview_to_path(app, &normalized);
            return;
        }
        navigate_webview_to_path(app, "/login");
        return;
    }

    let page = if !host.is_empty() && host != "open" && host != "navigate" {
        Some(host)
    } else if path.starts_with("navigate/") {
        Some(path.trim_start_matches("navigate/").to_string())
    } else if !path.is_empty() && path != "open" {
        Some(path.to_string())
    } else {
        None
    };

    if let Some(p) = page {
        let mapped = match p.as_str() {
            "home" => "dashboard",
            "schedule" => "calendar",
            "tasks" | "jobs" => "jobs",
            "team" | "cleaners" => "team",
            "invoices" => "invoices",
            "reports" | "reporting" => "reporting",
            "settings" | "profile" => "profile",
            other => other,
        };
        emit_navigate(app, mapped);
    }
}

fn desktop_init_script() -> String {
    let url = app_url();
    format!(
        r#"
      (function () {{
        try {{
          var mac = /mac/i.test(navigator.platform || '') || /Mac/.test(navigator.userAgent || '');
          window.__TIDYFLOW_DESKTOP__ = {{
            platform: mac ? 'macos' : 'windows',
            version: '0.1.0',
            appUrl: {url_json},
            deepLinkScheme: 'tidyflow'
          }};
          try {{
            sessionStorage.setItem('tidyflow-desktop-shell', '1');
            localStorage.setItem('tidyflow-desktop-shell', '1');
          }} catch (e) {{}}
          document.documentElement.dataset.tidyflowDesktop = '1';
          document.documentElement.classList.add('tidyflow-desktop');
          // Expose a tiny notify helper for the remote web app (no npm @tauri-apps on VPS).
          window.__TIDYFLOW_DESKTOP__.notify = function (title, body) {{
            try {{
              var t = window.__TAURI__;
              if (t && t.notification && typeof t.notification.sendNotification === 'function') {{
                return t.notification.sendNotification({{ title: title, body: body }});
              }}
              if (t && t.core && typeof t.core.invoke === 'function') {{
                return t.core.invoke('plugin:notification|notify', {{ title: title, body: body }});
              }}
            }} catch (e) {{}}
          }};
        }} catch (e) {{}}
      }})();
    "#,
        url_json = serde_json::to_string(&url).unwrap_or_else(|_| "\"https://app.tidyflowapp.com\"".into())
    )
}

fn build_menu(app: &tauri::AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let is_macos = cfg!(target_os = "macos");

    // —— Workspace / ops ——
    let nav_dashboard = MenuItem::with_id(app, "nav_dashboard", "Dashboard", true, None::<&str>)?;
    let nav_schedule = MenuItem::with_id(app, "nav_schedule", "Calendar / Schedule", true, None::<&str>)?;
    let nav_tasks = MenuItem::with_id(app, "nav_tasks", "Tasks / Jobs", true, None::<&str>)?;
    let nav_bookings = MenuItem::with_id(app, "nav_bookings", "Bookings", true, None::<&str>)?;
    let nav_chat = MenuItem::with_id(app, "nav_chat", "Chat", true, None::<&str>)?;
    let nav_monitor = MenuItem::with_id(app, "nav_monitor", "Live Monitor", true, None::<&str>)?;
    let nav_sheets = MenuItem::with_id(app, "nav_sheets", "Task Sync", true, None::<&str>)?;

    let navigate = Submenu::with_items(
        app,
        "Navigate",
        true,
        &[
            &nav_dashboard,
            &nav_schedule,
            &nav_tasks,
            &nav_bookings,
            &nav_chat,
            &nav_monitor,
            &nav_sheets,
        ],
    )?;

    // —— Manage ——
    let nav_properties = MenuItem::with_id(app, "nav_properties", "Properties", true, None::<&str>)?;
    let nav_clients = MenuItem::with_id(app, "nav_clients", "Clients", true, None::<&str>)?;
    let nav_booking_page =
        MenuItem::with_id(app, "nav_booking_page", "Booking Page", true, None::<&str>)?;
    let nav_safety = MenuItem::with_id(app, "nav_safety", "Safety & GPS", true, None::<&str>)?;
    let nav_rota = MenuItem::with_id(app, "nav_rota", "Rota Builder", true, None::<&str>)?;
    let nav_cleaners = MenuItem::with_id(app, "nav_cleaners", "Team / Cleaners", true, None::<&str>)?;
    let nav_leave = MenuItem::with_id(app, "nav_leave", "Leave Requests", true, None::<&str>)?;
    let nav_supplies = MenuItem::with_id(app, "nav_supplies", "Supplies", true, None::<&str>)?;
    let nav_announcements =
        MenuItem::with_id(app, "nav_announcements", "Announcements", true, None::<&str>)?;
    let nav_recurring =
        MenuItem::with_id(app, "nav_recurring", "Recurring Jobs", true, None::<&str>)?;
    let nav_issues = MenuItem::with_id(app, "nav_issues", "Issues", true, None::<&str>)?;
    let nav_hours = MenuItem::with_id(app, "nav_hours", "Working Hours", true, None::<&str>)?;

    let manage = Submenu::with_items(
        app,
        "Manage",
        true,
        &[
            &nav_properties,
            &nav_clients,
            &nav_booking_page,
            &nav_safety,
            &nav_rota,
            &nav_cleaners,
            &PredefinedMenuItem::separator(app)?,
            &nav_leave,
            &nav_supplies,
            &nav_announcements,
            &nav_recurring,
            &nav_issues,
            &nav_hours,
        ],
    )?;

    // —— Finance ——
    let nav_payroll = MenuItem::with_id(app, "nav_payroll", "Payroll", true, None::<&str>)?;
    let nav_invoices = MenuItem::with_id(app, "nav_invoices", "Client Invoices", true, None::<&str>)?;
    let nav_invoice_settings =
        MenuItem::with_id(app, "nav_invoice_settings", "Invoice Settings", true, None::<&str>)?;
    let nav_expenses = MenuItem::with_id(app, "nav_expenses", "Expenses", true, None::<&str>)?;
    let nav_integrations =
        MenuItem::with_id(app, "nav_integrations", "Integrations", true, None::<&str>)?;
    let nav_billing = MenuItem::with_id(app, "nav_billing", "Billing", true, None::<&str>)?;
    let nav_qa = MenuItem::with_id(app, "nav_qa", "QA Performance", true, None::<&str>)?;
    let nav_compliance = MenuItem::with_id(app, "nav_compliance", "Compliance", true, None::<&str>)?;
    let nav_reports = MenuItem::with_id(app, "nav_reports", "Analytics / Reports", true, None::<&str>)?;

    let finance = Submenu::with_items(
        app,
        "Finance",
        true,
        &[
            &nav_payroll,
            &nav_invoices,
            &nav_invoice_settings,
            &nav_expenses,
            &PredefinedMenuItem::separator(app)?,
            &nav_integrations,
            &nav_billing,
            &nav_qa,
            &nav_compliance,
            &nav_reports,
        ],
    )?;

    // —— Account: Profile + Logout ——
    // Separate items (a MenuItem can only live in one parent menu).
    let account_profile =
        MenuItem::with_id(app, "account_profile", "Profile", true, Some("CmdOrCtrl+,"))?;
    let account_profile_app =
        MenuItem::with_id(app, "account_profile_app", "Profile…", true, None::<&str>)?;
    let account_notifications =
        MenuItem::with_id(app, "account_notifications", "Notifications", true, None::<&str>)?;
    let account_digests =
        MenuItem::with_id(app, "account_digests", "Digests", true, None::<&str>)?;
    let account_logout =
        MenuItem::with_id(app, "account_logout", "Log Out", true, Some("CmdOrCtrl+Shift+Q"))?;

    let account = Submenu::with_items(
        app,
        "Account",
        true,
        &[
            &account_profile,
            &account_notifications,
            &account_digests,
            &PredefinedMenuItem::separator(app)?,
            &account_logout,
        ],
    )?;

    let reload = MenuItem::with_id(app, "view_reload", "Reload", true, Some("CmdOrCtrl+R"))?;
    let view = Submenu::with_items(
        app,
        "View",
        true,
        &[
            &reload,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::fullscreen(app, None)?,
        ],
    )?;

    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;

    let help_support =
        MenuItem::with_id(app, "help_support", "Support Center", true, None::<&str>)?;
    let open_web = MenuItem::with_id(app, "help_web", "Open in Browser", true, None::<&str>)?;
    let help = Submenu::with_items(app, "Help", true, &[&help_support, &open_web])?;

    if is_macos {
        let about = PredefinedMenuItem::about(app, Some("TidyFlow"), None)?;
        let services = PredefinedMenuItem::services(app, None)?;
        let hide = PredefinedMenuItem::hide(app, None)?;
        let hide_others = PredefinedMenuItem::hide_others(app, None)?;
        let show_all = PredefinedMenuItem::show_all(app, None)?;
        let quit = PredefinedMenuItem::quit(app, None)?;

        let app_menu = Submenu::with_items(
            app,
            "TidyFlow",
            true,
            &[
                &about,
                &PredefinedMenuItem::separator(app)?,
                &account_profile_app,
                &PredefinedMenuItem::separator(app)?,
                &services,
                &PredefinedMenuItem::separator(app)?,
                &hide,
                &hide_others,
                &show_all,
                &PredefinedMenuItem::separator(app)?,
                &quit,
            ],
        )?;

        let file = Submenu::with_items(
            app,
            "File",
            true,
            &[&PredefinedMenuItem::close_window(app, None)?],
        )?;

        let window = Submenu::with_items(
            app,
            "Window",
            true,
            &[
                &PredefinedMenuItem::minimize(app, None)?,
                &PredefinedMenuItem::maximize(app, None)?,
                &PredefinedMenuItem::separator(app)?,
                &PredefinedMenuItem::close_window(app, None)?,
            ],
        )?;

        Menu::with_items(
            app,
            &[
                &app_menu,
                &file,
                &edit,
                &view,
                &navigate,
                &manage,
                &finance,
                &account,
                &window,
                &help,
            ],
        )
    } else {
        let file_quit = MenuItem::with_id(app, "file_quit", "Exit", true, Some("Alt+F4"))?;
        let file = Submenu::with_items(app, "File", true, &[&file_quit])?;
        Menu::with_items(
            app,
            &[
                &file, &edit, &view, &navigate, &manage, &finance, &account, &help,
            ],
        )
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let origin = app_origin();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            // Second instance → forward deep-link args to the running app.
            for arg in argv.iter().skip(1) {
                if arg.starts_with("tidyflow://") || arg.contains("tidyflowapp.com") {
                    handle_deep_link_url(&app, arg);
                }
            }
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.set_focus();
                let _ = w.unminimize();
                let _ = w.show();
            }
        }))
        .setup(move |app| {
            let menu = build_menu(app.handle())?;
            app.set_menu(menu)?;

            // Register custom scheme (macOS / Windows).
            #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
            {
                let _ = app.deep_link().register("tidyflow");
            }

            let handle = app.handle().clone();
            app.deep_link().on_open_url(move |event| {
                for url in event.urls() {
                    handle_deep_link_url(&handle, url.as_str());
                }
            });

            // Cold-start deep links (if any).
            match app.deep_link().get_current() {
                Ok(Some(urls)) => {
                    for url in urls {
                        handle_deep_link_url(app.handle(), url.as_str());
                    }
                }
                _ => {}
            }

            let _ = origin; // reserved for future universal-link host checks

            // Start on premium splash (local), which then opens the live TidyFlow web app.
            let _window = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("TidyFlow")
                .inner_size(1440.0, 900.0)
                .min_inner_size(1100.0, 700.0)
                .resizable(true)
                .center()
                .initialization_script(&desktop_init_script())
                .build()?;

            Ok(())
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            // Navigate
            "nav_dashboard" => emit_navigate(&app, "dashboard"),
            "nav_schedule" => emit_navigate(&app, "calendar"),
            "nav_tasks" => emit_navigate(&app, "jobs"),
            "nav_bookings" => emit_navigate(&app, "bookings"),
            "nav_chat" => emit_navigate(&app, "chat"),
            "nav_monitor" => emit_navigate(&app, "monitor"),
            "nav_sheets" => emit_navigate(&app, "sheets"),
            // Manage
            "nav_properties" => emit_navigate(&app, "properties"),
            "nav_clients" => emit_navigate(&app, "clients"),
            "nav_booking_page" => emit_navigate(&app, "booking-widget"),
            "nav_safety" => emit_navigate(&app, "safety"),
            "nav_rota" => emit_navigate(&app, "rota"),
            "nav_cleaners" => emit_navigate(&app, "team"),
            "nav_leave" => emit_navigate(&app, "leave"),
            "nav_supplies" => emit_navigate(&app, "supplies"),
            "nav_announcements" => emit_navigate(&app, "announcements"),
            "nav_recurring" => emit_navigate(&app, "recurring-jobs"),
            "nav_issues" => emit_navigate(&app, "issues"),
            "nav_hours" => emit_navigate(&app, "working-hours"),
            // Finance
            "nav_payroll" => emit_navigate(&app, "payroll"),
            "nav_invoices" => emit_navigate(&app, "invoices"),
            "nav_invoice_settings" => emit_navigate(&app, "invoice-settings"),
            "nav_expenses" => emit_navigate(&app, "expenses"),
            "nav_integrations" => emit_navigate(&app, "integrations"),
            "nav_billing" => emit_navigate(&app, "billing"),
            "nav_qa" => emit_navigate(&app, "qa"),
            "nav_compliance" => emit_navigate(&app, "compliance"),
            "nav_reports" => emit_navigate(&app, "reporting"),
            // Account
            "account_profile" | "account_profile_app" | "nav_settings" | "tools_settings" => {
                emit_navigate(&app, "profile")
            }
            "account_notifications" | "nav_notifications" => {
                emit_navigate(&app, "notifications")
            }
            "account_digests" => emit_navigate(&app, "digests"),
            "account_logout" => emit_logout(&app),
            "view_reload" => {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.eval("window.location.reload()");
                }
            }
            "help_support" => {
                let _ = tauri_plugin_opener::open_url(support_url(), None::<&str>);
            }
            "help_web" => {
                let _ = tauri_plugin_opener::open_url(app_url(), None::<&str>);
            }
            "file_quit" => app.exit(0),
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("error while running TidyFlow desktop");
}
