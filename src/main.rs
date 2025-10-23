use input::{
    Libinput, LibinputInterface,
    event::{
        Event,
        // EventTrait,
        // device::DeviceEvent,
        keyboard::{KeyboardEvent, KeyboardEventTrait},
        pointer::PointerEvent, //PointerEventTrait
    },
};
use libc::{O_RDONLY, O_RDWR, O_WRONLY};
use std::fs::{File, OpenOptions};
use std::os::unix::{fs::OpenOptionsExt, io::OwnedFd};
use std::path::Path;

struct Interface;

impl LibinputInterface for Interface {
    fn open_restricted(&mut self, path: &Path, flags: i32) -> Result<OwnedFd, i32> {
        // TODO: Investigate flags further
        println!("Opening {} with flags {}", path.display(), flags);
        let read_only = (O_RDONLY != 0) & (flags != 0);
        let read_write = (O_RDWR != 0) & (flags != 0);
        let write_only = (O_WRONLY != 0) & (flags != 0);
        OpenOptions::new()
            .custom_flags(flags)
            .read(read_only | read_write)
            .write(write_only | read_write)
            .open(path)
            .map(|file| file.into())
            .map_err(|err| err.raw_os_error().unwrap())
    }
    fn close_restricted(&mut self, fd: OwnedFd) {
        drop(File::from(fd));
    }
}

fn main() {
    let mut input = Libinput::new_with_udev(Interface);
    input.udev_assign_seat("seat0").unwrap();
    loop {
        input.dispatch().unwrap();
        for event in &mut input {
            // println!("Got event: {:?}", event);
            match event {
                Event::Keyboard(KeyboardEvent::Key(keyboard_event)) => {
                    println!("{:?}", keyboard_event.key());
                }
                Event::Pointer(PointerEvent::Motion(pointer_event)) => {
                    println!("{:?}", pointer_event);
                }
                _ => {
                    println!("Unhandled event: {:?}", event);
                }
            }
        }
    }
}
