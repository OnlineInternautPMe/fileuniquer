# fileuniquer

CLI program to manage duplicated files (by content) and organize them by name extension

**DISCLAIMER**: **This program still is experimental and have issues!! do not use it unless you already securely copied all the files you want to process**

## Prerequisites

Install the latest cargo version (with rustc compiler)

## Build & Run

Simply build and run with

```
cargo build
```

Or

```
cargo build --release
```

You can get the compiled binary file from target dir

## How to use it

Running the binary for the first time will output:

```
fileuniquer
Ready to receive files in input dir
Ready to put files in output dir
Input and/or output dir already created, did nothing else
Work done
```

And will create empty "input" and "output" dirs

Running again without any option will output:

```
fileuniquer
Now can start commands:
	- unique: get files in input dir and unique them into output dir
	- extend: group non repeated files (in output dir) into file types (again into output dir) (input dir must be empty)
Work done
```

Now you can put all the files you want to process into the input dir while keeping empty the output dir

Running ``fileuniquer unique`` will create a dir with the calculated blake3 hash (as an hexadecimal string) of the file content of each processed file within the output dir and store the files of the same calculated content hash within this created dir (files with the same content and name will be deleted)

Running ``fileuniquer extend`` will create a dir with all the found file extensions in output dir (with a "no_extension" dir for those files without a name extension) and store each file (the only ones that have no more than one file in the content hash dir they belong to) within its corresponding extension dir. Files with same content but different name must be resolved before being grouped into the extension dirs (that's your choice!!)
