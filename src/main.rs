fn main() {
    unsafe {
        let options = 0;
        let mut status = 0;
        let x: libc::pid_t = libc::fork();
        match x {
            0 => {
                let command = std::ffi::CString::new("ls").expect("needs a string!");
                let argv = [command.as_ptr(), std::ptr::null()];
                println!("you are the child process");
                libc::execvp(command.as_ptr(), argv.as_ptr());
            }

            -1 => println!("fork failed"),
            _ => {
                libc::waitpid(x, &mut status, options);
                println!("child process done !");
            }
        }
    }
}
