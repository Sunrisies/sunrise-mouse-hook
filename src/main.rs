use auto_launch::AutoLaunch;
use enigo::Direction::Press;
use enigo::Direction::Release;
use enigo::{Enigo, Key, Keyboard, Settings};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleA;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;
// 简单的日志函数（可选）
fn log_message(msg: &str) {
    use std::fs::OpenOptions;
    use std::io::Write;
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("mouse_hook.log")
    {
        let _ = writeln!(file, "{}", msg);
    }
}
unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        // let mouse_struct = &*(lparam.0 as *const MSLLHOOKSTRUCT);
        let mouse_struct = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };

        match wparam.0 as u32 {
            // WM_LBUTTONDOWN => log_message("左键按下: ({}, {})", mouse_struct.pt.x, mouse_struct.pt.y),
            // WM_LBUTTONUP => log_message("左键释放: ({}, {})", mouse_struct.pt.x, mouse_struct.pt.y),
            // WM_RBUTTONDOWN => log_message("右键按下: ({}, {})", mouse_struct.pt.x, mouse_struct.pt.y),
            // WM_RBUTTONUP => log_message("右键释放: ({}, {})", mouse_struct.pt.x, mouse_struct.pt.y),
            // WM_MOUSEMOVE => log_message("鼠标移动: ({}, {})", mouse_struct.pt.x, mouse_struct.pt.y),
            WM_XBUTTONDOWN => {
                let button = ((mouse_struct.mouseData >> 16) & 0xFFFF) as u16;
                match button {
                    XBUTTON1 => {
                        log_message("侧键1按下 (后退) -> 模拟 Ctrl+C");
                        // 使用 enigo 模拟键盘输入
                        let mut enigo = Enigo::new(&Settings::default()).unwrap();
                        enigo.key(Key::Control, Press).unwrap();
                        enigo.key(Key::Unicode('c'), Press).unwrap();
                        enigo.key(Key::Unicode('c'), Release).unwrap();
                        enigo.key(Key::Control, Release).unwrap();

                        // 返回非零值以阻止事件传递
                        return LRESULT(1);
                    }
                    XBUTTON2 => {
                        log_message("侧键2按下 (前进) -> 模拟 Ctrl+V");
                        // 使用 enigo 模拟键盘输入
                        let mut enigo = Enigo::new(&Settings::default()).unwrap();
                        enigo.key(Key::Control, Press).unwrap();
                        enigo.key(Key::Unicode('v'), Press).unwrap();
                        enigo.key(Key::Unicode('v'), Release).unwrap();
                        enigo.key(Key::Control, Release).unwrap();

                        // 返回非零值以阻止事件传递
                        return LRESULT(1);
                    }
                    _ => log_message(&format!("未知侧键按下: {}", button)),
                }
            }
            WM_XBUTTONUP => {
                let button = ((mouse_struct.mouseData >> 16) & 0xFFFF) as u16;

                match button {
                    XBUTTON1 => {
                        log_message(&format!(
                            "侧键1释放 (后退): ({}, {})",
                            mouse_struct.pt.x, mouse_struct.pt.y,
                        ));
                        // 返回非零值以阻止事件传递
                        return LRESULT(1);
                    }
                    XBUTTON2 => {
                        log_message(&format!(
                            "侧键2释放 (前进): ({}, {})",
                            mouse_struct.pt.x, mouse_struct.pt.y,
                        ));
                        // 返回非零值以阻止事件传递
                        return LRESULT(1);
                    }
                    _ => log_message(&format!(
                        "未知侧键释放: {} (位置: {}, {})",
                        button, mouse_struct.pt.x, mouse_struct.pt.y,
                    )),
                }
            }

            _ => log_message(&format!("其他鼠标事件: {}", wparam.0)),
        }
    }
    // CallNextHookEx(Some(HHOOK::default()), code, wparam, lparam)
    unsafe { CallNextHookEx(Some(HHOOK::default()), code, wparam, lparam) }
}

fn main() -> Result<()> {
    // ----- 开机自启设置 -----
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(path_str) = exe_path.to_str() {
            let auto = AutoLaunch::new(
                "鼠标侧键增强", // 显示在注册表/任务管理器中的名称
                path_str,
                auto_launch::WindowsEnableMode::CurrentUser,
                &[] as &[&str], // 启动参数（可以留空）
            );
            // 启用自启（如果已存在且路径正确，不会重复添加）
            if let Err(e) = auto.enable() {
                // 出错时可以将错误写入日志文件，因为终端被隐藏了
                // 这里暂时用 elog_message，但无窗口时看不到，建议改用日志文件
                log_message(&format!("开机自启设置失败: {}", e));
            } else {
                log_message("开机自启设置成功");

                // 成功时可以写入日志，或者不输出
            }
        }
    }
    unsafe {
        let hmod = GetModuleHandleA(None)?;

        let hook = SetWindowsHookExA(WH_MOUSE_LL, Some(mouse_proc), Some(HINSTANCE(hmod.0)), 0)?;

        log_message("鼠标钩子已启用，按 Esc 键退出...");

        let mut msg = MSG::default();
        while GetMessageA(&mut msg, Some(HWND::default()), 0, 0).into() {
            // if msg.message == WM_KEYDOWN && msg.wParam.0 == VK_ESCAPE as usize {
            //     break;
            // }
            let _ = TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }

        UnhookWindowsHookEx(hook)?;
    }
    Ok(())
}
