use std::boxed::Box;
use crate::Config;
use std::{thread, time::Duration};

use core_graphics::event::CGEvent;
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use core_graphics::geometry::CGPoint;

use core_foundation::string::CFString;
use core_foundation::base::TCFType;



pub struct WindowInfo 
{
    pub element: accessibility_sys::AXUIElementRef,
    pub title: Option<String>,
    pub pid: i32,
}



impl WindowInfo 
{
    fn new() -> Option<WindowInfo> {
       let src = CGEventSource::new(CGEventSourceStateID::CombinedSessionState).ok()?;
       let event = CGEvent::new(src).ok()?;
       let pos: CGPoint = event.location();

       unsafe {
           let sys = accessibility_sys::AXUIElementCreateSystemWide();
           if sys.is_null() { return None; }

           let mut elem: accessibility_sys::AXUIElementRef = std::ptr::null_mut();
           let err = accessibility_sys::AXUIElementCopyElementAtPosition(
               sys, pos.x as f32, pos.y as f32, &mut elem,
           );
           if err != accessibility_sys::kAXErrorSuccess || elem.is_null() { return None; }

           let attr = CFString::new(accessibility_sys::kAXWindowAttribute);
           let mut window: *const std::ffi::c_void = std::ptr::null();
           let err = accessibility_sys::AXUIElementCopyAttributeValue(
               elem, attr.as_concrete_TypeRef(), &mut window,
           );
           if err != accessibility_sys::kAXErrorSuccess || window.is_null() { return None; }
           let window = window as accessibility_sys::AXUIElementRef;

           let title = {
               let attr = CFString::new(accessibility_sys::kAXTitleAttribute);
               let mut val: *const std::ffi::c_void = std::ptr::null();
               let err = accessibility_sys::AXUIElementCopyAttributeValue(
                   window, attr.as_concrete_TypeRef(), &mut val,
               );
               if err == accessibility_sys::kAXErrorSuccess && !val.is_null() {
                   Some(core_foundation::string::CFString::wrap_under_get_rule(val as *const _).to_string())
               } else {
                   None
               }
           };

           let mut pid: i32 = 0;
           accessibility_sys::AXUIElementGetPid(window, &mut pid);

           Some(WindowInfo { element: window, title, pid })
       }
    }
    pub fn focus(&self) 
    {
        unsafe {
            let action = CFString::new(accessibility_sys::kAXRaiseAction);
            accessibility_sys::AXUIElementPerformAction(self.element, action.as_concrete_TypeRef());
        }


    }

}



pub fn handle_function(cfg: Box<Config>)
{   
    loop {
        
        if let Some(thing) = WindowInfo::new(){
            thing.focus();
            println!("Focused?? {:?}", thing.title);          
        }

        thread::sleep(Duration::from_secs(cfg.delay.clone() as u64));
    }

}
