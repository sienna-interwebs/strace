fn main() {
    unsafe {
        let options = 0;
        let mut status = 0;
        let x: libc::pid_t = libc::fork();
        match x {
            0 => println!("you are the child process"),
            -1 => println!("fork failed"),
            _ => {
                libc::waitpid(x, &mut status, options);
                println!("child process done !");
            }
        }
    }
}
