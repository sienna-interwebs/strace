fn main() {
    unsafe {
        let options = 0;
        let mut status = 0;
        let x: libc::pid_t = libc::fork();
        match x {
            0 => {
                let command = std::ffi::CString::new("sleep").expect("needs a string!");
                let duration = std::ffi::CString::new("30").expect("needs a duration");
                let argv = [command.as_ptr(), duration.as_ptr(), std::ptr::null()];
                println!("you are the child process");
                if libc::execvp(command.as_ptr(), argv.as_ptr()) == -1 {
                    eprintln!(
                        "{} : {}",
                        command.to_str().unwrap(),
                        std::io::Error::last_os_error()
                    );
                }
                libc::_exit(127);
            }

            -1 => println!("fork failed"),
            _ => {
                println!("{}", &x);
                libc::waitpid(x, &mut status, options);
                if libc::WIFEXITED(status) {
                    println!("exited with {}", libc::WEXITSTATUS(status));
                }
                if libc::WIFSIGNALED(status) {
                    println!("killed by signal {}", libc::WTERMSIG(status));
                }
            }
        }
    }
}
