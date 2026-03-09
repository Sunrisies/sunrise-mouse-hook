use enigo::Direction::Press;
use enigo::Direction::Release;
use enigo::{Enigo, Key, Keyboard, Settings};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleA;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;
unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let mouse_struct = &*(lparam.0 as *const MSLLHOOKSTRUCT);

        match wparam.0 as u32 {
            WM_LBUTTONDOWN => println!("左键按下: ({}, {})", mouse_struct.pt.x, mouse_struct.pt.y),
            WM_LBUTTONUP => println!("左键释放: ({}, {})", mouse_struct.pt.x, mouse_struct.pt.y),
            WM_RBUTTONDOWN => println!("右键按下: ({}, {})", mouse_struct.pt.x, mouse_struct.pt.y),
            WM_RBUTTONUP => println!("右键释放: ({}, {})", mouse_struct.pt.x, mouse_struct.pt.y),
            WM_MOUSEMOVE => println!("鼠标移动: ({}, {})", mouse_struct.pt.x, mouse_struct.pt.y),
            WM_XBUTTONDOWN => {
                let button = ((mouse_struct.mouseData >> 16) & 0xFFFF) as u16;
                match button {
                    XBUTTON1 => {
                        println!("侧键1按下 (后退) -> 模拟 Ctrl+C");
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
                        println!("侧键2按下 (前进) -> 模拟 Ctrl+V");
                        // 使用 enigo 模拟键盘输入
                        let mut enigo = Enigo::new(&Settings::default()).unwrap();
                        enigo.key(Key::Control, Press).unwrap();
                        enigo.key(Key::Unicode('v'), Press).unwrap();
                        enigo.key(Key::Unicode('v'), Release).unwrap();
                        enigo.key(Key::Control, Release).unwrap();

                        // 返回非零值以阻止事件传递
                        return LRESULT(1);
                    }
                    _ => println!(
                        "未知侧键按下: {} (位置: {}, {})",
                        button, mouse_struct.pt.x, mouse_struct.pt.y
                    ),
                }
            }
            WM_XBUTTONUP => {
                let button = ((mouse_struct.mouseData >> 16) & 0xFFFF) as u16;

                match button {
                    XBUTTON1 => {
                        println!(
                            "侧键1释放 (后退): ({}, {})",
                            mouse_struct.pt.x, mouse_struct.pt.y
                        );
                        // 返回非零值以阻止事件传递
                        return LRESULT(1);
                    }
                    XBUTTON2 => {
                        println!(
                            "侧键2释放 (前进): ({}, {})",
                            mouse_struct.pt.x, mouse_struct.pt.y
                        );
                        // 返回非零值以阻止事件传递
                        return LRESULT(1);
                    }
                    _ => println!(
                        "未知侧键释放: {} (位置: {}, {})",
                        button, mouse_struct.pt.x, mouse_struct.pt.y
                    ),
                }
            }

            _ => println!("其他鼠标事件: {}", wparam.0),
        }
    }
    CallNextHookEx(Some(HHOOK::default()), code, wparam, lparam)
}

fn main() -> Result<()> {
    unsafe {
        let hmod = GetModuleHandleA(None)?;

        let hook = SetWindowsHookExA(WH_MOUSE_LL, Some(mouse_proc), Some(HINSTANCE(hmod.0)), 0)?;

        println!("鼠标钩子已启用，按 Esc 键退出...");

        let mut msg = MSG::default();
        while GetMessageA(&mut msg, Some(HWND::default()), 0, 0).into() {
            // if msg.message == WM_KEYDOWN && msg.wParam.0 == VK_ESCAPE as usize {
            //     break;
            // }
            TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }

        UnhookWindowsHookEx(hook)?;
    }
    Ok(())
}
