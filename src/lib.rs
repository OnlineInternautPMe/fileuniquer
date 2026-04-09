mod hash;

mod file;

pub mod main {
    use crate::hash;

    use crate::file;

    use std::path::Path;
    use std::io;
    use std::fs;
    use std::ffi::{OsStr, OsString};
    use std::collections::HashSet;

    pub fn start(args: Vec<String>) -> io::Result<()> {
        let input_path = Path::new("./input");
        let output_path = Path::new("./output");

        let input_exists = input_path.exists();
        let output_exists = output_path.exists();

        if !input_exists {
            fs::create_dir(input_path)?;
            println!("Ready to receive files in input dir");
        }
        if !output_exists {
            fs::create_dir(output_path)?;
            println!("Ready to put files in output dir");
        }

        let input_is_empty = file::main::is_directory_empty(input_path)?;
        let output_is_empty = file::main::is_directory_empty(output_path)?;

        if !input_exists || !output_exists {
            println!("Input and/or output dir already created, did nothing else");
        } else if(args.len() < 2) {
            println!("Now can start commands:\n\t- unique: get files in input dir and unique them into output dir\n\t- extend: group non repeated files (in output dir) into file types (again into output dir) (input dir must be empty)");
        } else if(args[1] == String::from("unique")) {
            if input_is_empty {
                println!("input dir is empty. Doing nothing");
            } else if !output_is_empty {
                println!("output dir is not empty. Doing nothing");
            } else {
                println!("Starting unique");
                file::main::find_files_recursive(input_path, |path: &Path| {
                    let name_format = path.file_name().unwrap();
                    let format = if let Some(extension) = path.extension() { extension } else { OsStr::new("no_extension") };
                    let hash = hash::main::calculate_blake3_768_of_file(path).unwrap();

                    let dst_dir_pb = output_path.join(hash.as_str());
                    let dst_dir_path = dst_dir_pb.as_path();
                    if !dst_dir_path.exists() { fs::create_dir(dst_dir_path); }

                    let dst_file_pb = dst_dir_path.join(Path::new(name_format));
                    let dst_file_path = dst_file_pb.as_path();

                    if !dst_file_path.exists() {
                        fs::rename(path, dst_file_path);
                    } else {
                        println!("Found {:?} duplicate of {:?}", path.display(), dst_file_path.display());
                        fs::remove_file(path);
                    }
                })?;

                fs::remove_dir_all(input_path)?;
                fs::create_dir(input_path)?;
            }
        } else if(args[1] == String::from("extend")) {
            if output_is_empty {
                println!("output dir is empty. Doing nothing");
            } else if !input_is_empty {
                println!("input dir is not empty. Doing nothing");
            } else {
                fs::remove_dir(input_path)?;
                fs::rename(output_path, input_path)?;
                fs::create_dir(output_path)?;

                let mut hash_set = HashSet::new();

                println!("Starting extend");
                file::main::find_files_recursive(input_path, |path: &Path| {
                    let name_format = path.file_name().unwrap();
                    let format = if let Some(extension) = path.extension() { extension } else { OsStr::new("no_extension") };
                    let parent_dir = path.parent().unwrap();

                    if file::main::number_files_in_dir(parent_dir).unwrap() > 1 {
                        let othercopy = parent_dir.as_os_str();
                        hash_set.insert(OsString::from(othercopy));
                    } else {
                        let dst_dir_pb = output_path.join(format);
                        let dst_dir_path = dst_dir_pb.as_path();
                        if !dst_dir_path.exists() {
                            fs::create_dir(dst_dir_path).unwrap();
                        }

                        let dst_path_pb = dst_dir_path.join(name_format);
                        let dst_path = dst_path_pb.as_path();
                        fs::rename(path, dst_path).unwrap();

                        if file::main::is_directory_empty(parent_dir).unwrap() {
                            fs::remove_dir(parent_dir).unwrap();
                        }
                    }
                })?;

                for to_solve_path in hash_set.iter() {
                    println!("More than one file in {:?}. Need to resolve", to_solve_path.display());
                }

                println!("Now output dir has extended dirs and files. If you have pending files to review in input dir:\n\t1) move output dir to another place\n\t2) rename input dir to output\n\t3) run again this command twice");
            }
        } else {
            println!("{:?} not an available command. Commands:\n\t- unique: get files in input dir and unique them into output dir\n\t- extend: group non repeated files (in output dir) into file types (again into output dir) (input dir must be empty)", args[1]);
        }

        println!("Work done");

        Ok(())
    }
}
