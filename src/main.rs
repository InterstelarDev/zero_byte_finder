use std::env;
use std::fs;
use std::process;
//Features to add: -d flag for deleting 0/byte files
//Im gonna add comments here to remmember what I've learnt 
fn main() {
    //collects args
    let args: Vec<String> = env::args().collect(); 

    //the directory passed in the arguments is set to dir
    //if a path is passed dir is set to the path
    //if there is no path the path set is the directory the fuction is running in
    let dir = match args.get(1) {
        Some(path) => path,
        None => ".",
    };

    println!("Scanning: {}", dir);

    //entries is set to a list of files in the directory
    //if it is able to read the directory/if there are files, entries is set to the lsit of those files
    //if it cannot read directory it returns an error, and exits the application
    //if there are no files it willr return an emtpty list
    let entries = match fs::read_dir(dir) {
        Ok(list) => list,
        Err(e) => {
            eprintln!("Error, Could not read directory: {}, {}", dir, e);
            process::exit(1);
        }
    };

    //sets a counter, used later 
    let mut count = 0;

    //for loop
    //for each entry checks if the file exists, if it does, its passed into file
    //if it doesnt, nothing is passed and the program continues
    //next it checks file metadata
    //if metadata is there it will pass it to metadata, if not, nothing is passed 
    //lastly it checks if the metadata of each file equals to 0
    //if it does it debugs the file path of it , and updates count
    for entry in entries {
        let file = match entry {
            Ok(f) => f,
            Err(_) => continue,
        };

        let metadata = match file.metadata() {
            Ok(m) => m,
            Err(_) => continue
        };

        if metadata.is_file() && metadata.len() == 0 {
            println!("Empty: {:?}", file.path());
            count += 1; 
        }
    }

    //finally the program checks if the count is greater than 0
    //if it isnt it says no 0 byte files were found
    //if it is then the program prints how many empty files it found
    if count == 0{
        println!("No 0-byte/empty files found")
    }
    else {
        println!("Process Complete, Found {} empty files", count)
    }
}
