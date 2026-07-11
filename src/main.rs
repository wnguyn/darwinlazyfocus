use macos_accessibility_client::accessibility::application_is_trusted;
use std::thread;
use std::env;
use std::boxed::Box;

mod handle;

pub struct Config {
    delay: u32,
    // more later on (for absolute sure...)
}

impl Config {
    pub fn new() -> Self 
    {
        let delay: u32 = env::var("DELAY")
            .unwrap()
            .parse::<u32>()
            .unwrap();
        Self {
            delay,
        }

    }
}



fn main() {
    println!("started function");
    let cfg: Box<Config> = Box::new(Config::new());

    if application_is_trusted() 
    {
        thread::spawn(move || {
           handle::handle_function(cfg); 
        }).join().unwrap();

    } else {
        println!("ze bluetooth device is not ready to pair....");
    }
}
