use std::io::Read;
use sha2::{Sha256, Digest};

fn main() {
    let args = std::env::args().collect::<Vec<String>>();
    if args.len() != 2 {
        println!("Usage: hash abc.txt");
        std::process::exit(1);
    }

    let filename = &args[1];

    let mut file = match std::fs::File::open(filename){
        Ok(file) => file,
        Err(_) => {
            println!("file not found");
            std::process::exit(1);
        }
    };

    let mut file_data = String::new();
    match file.read_to_string(&mut file_data) {
        Ok(size) => println!("file read successfully, size: {size}"),
        Err(e) => {
            println!("Issue reading file: {}", e);
            std::process::exit(1);
        }
    }

    println!("file data: {}",file_data);

    let mut hasher = Sha256::new();

    hasher.update(file_data.as_bytes());

    let hash = hasher.finalize();


    print!("file hash Sha256: " );

    for b in hash {
        print!("{:x}:",b);
    }
    
}
