use sysinfo::{Pid, System};
use std::io;

fn input() -> u32{
    let mut input = String::new();
    loop{
        println!("1 Вывод информации об устройстве;");
        println!("2 Вывод процессов");
        println!("3 Завершить процесс по PID");
        println!("0 / 4 Выход");
        io::stdin()
        .read_line(&mut input)
        .expect("Ошибка чтения линии");
        let input: u32 = input.trim().parse().expect("Ошибка конвертации");
        println!("");
        return input
    }
}
fn sys_info(sys: &System){
    let os_name = System::name().unwrap_or_else(|_| "Неизвестно".to_string());
    let os_version = System::kernel_version().unwrap_or_else(|_| "Неизвестно".to_string());
    let host_name = System::host_name().unwrap_or_else(|_| "Неизвестно".to_string());

    println!("Общая информация о компьютере: ");
    println!("Os {}", os_name);
    println!("os_version {}", os_version);
    println!("host_name {}", host_name);
    println!("Total memory {} ГБ", sys.total_memory() / 1024 / 1024 / 1024);
    println!("Used memory {} МБ", sys.used_memory() / 1024 / 1024);
    println!("");
}

fn main() {
    let sys = System::new_all().expect("Не удалось получить данные о системе");
    loop{
        match input(){
            1 => {
                sys_info(&sys);
            } 
            2 => {
                let sys = System::new_all().expect("Не удалось получить данные о системе");
                for(pid, process) in sys.processes(){
                println!("[{:<6}] {:<25} {:<3} МБ", pid,  process.name().to_string_lossy(), process.memory() / 1024 / 1024);
                }
                println!("");
            }
            3 =>{
                let mut input = String::new();
                println!("Введите PID");
                io::stdin()
                .read_line(&mut input)
                .expect("Ошибка чтения линии");
                let pid_num: usize = input.trim().parse().expect("Ошибка конвертации");
                let pid = Pid::from(pid_num);
                println!("");
                if let Some(process) = sys.process(pid){
                    if process.kill(){
                        println!("Процесс завершен");
                    } else{
                        println!("Не удалось завершить процесс!");
                    }
                }
            }
            0 | 4 =>{
                println!("Выход..");
                break;
            }
            _ => {
                println!("Вы ничего не выбрали, повторите или пошла нахуй.");
            }
        }
    }
}
