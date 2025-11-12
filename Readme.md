# 7-zip password recovery
(via brute force attack ;-))

## Usage

It's a simple terminal app:

    hack_7z_pw <OPTIONS> [ARCHIVE_NAME]

    Options:

    -h    	--help      	show this help
    -l <#>	--length <#>	# = maximal password length
    -V    	--version   	show program version


## Speed tests

**Results for simple inner password check (if..then):**

    Checking passwords with length of 1 character...done in 0.000 secs!
    Checking passwords with length of 2 characters...done in 0.001 secs!
    Checking passwords with length of 3 characters...done in 0.010 secs!
    Checking passwords with length of 4 characters...done in 0.562 secs!
    Checking passwords with length of 5 characters...done in 49.993 secs!
    Checking passwords with length of 6 characters...done in 4719.079 secs!


**Results for testing a real 7-zip archive:**

    Checking passwords with length of 1 character...done in 0.421 secs!
    Checking passwords with length of 2 characters...done in 3.387 secs!
    Checking passwords with length of 3 characters...done in 304.269 secs!


## Dependencies

You must have the 7z unpacker installed (the terminal version). For Linux and MacOS is should run
"out-of-the-box". The unpacker executeable ist hardcoded to '/usr/bin/7z'. For windows
you must change this path to your right location.
