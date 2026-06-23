use libc::{iovec, pid_t, process_vm_readv, process_vm_writev, sleep};
use std::{collections::HashSet, mem::MaybeUninit, panic, usize};

fn main() {
    let mem_start: *mut u8 = 0x7ffec055d000 as *mut u8;
    let mem_end: *mut u8 = 0x7ffec057e000 as *mut u8;
    let size = mem_end as usize - mem_start as usize;
    let pid = 42366;
    let mut target = 391;
    let mut output = vec![0usize; 32];
    let mut epochs = 10;
    let mut n = 0;
    while (epochs != 0 && output.len() != 1) {
        let mut run = memory_dump(size, pid, mem_start as *mut u8, target + n);
        println!("{run:?}");
        unsafe { sleep(5) };
        let mut run2 = memory_dump(size, pid, mem_start as *mut u8, target + n + 1);
        println!("{run2:?}");
        let set: HashSet<_> = run.into_iter().collect();
        run2.retain(|add| set.contains(add));
        n += 1;
        epochs -= 1;
        output = run2;
    }
    make_money(output, 100000, pid);
}

fn memory_dump(total_size: usize, pid: pid_t, start_address: *mut u8, target: i32) -> Vec<usize> {
    //start adress, toal size, pid
    let buffer_size = 4096usize;
    let mut buffer: Box<[MaybeUninit<_>]> = Box::<[u8]>::new_uninit_slice(buffer_size);
    let mut addresses = Vec::new();
    let mut total_read = 0;
    while total_read < total_size {
        let remaining = total_size - total_read;
        let current_reading = if remaining < buffer_size {
            remaining
        } else {
            buffer_size
        };

        let local = iovec {
            iov_base: (buffer.as_mut_ptr()).cast(),
            iov_len: current_reading,
        };
        let remote = iovec {
            iov_base: unsafe { (start_address.add(total_read)).cast() },
            iov_len: current_reading,
        };

        let read_bytes = unsafe { process_vm_readv(pid, &local, 1, &remote, 1, 0) };
        if read_bytes == -1 {
            eprintln!("{}", std::io::Error::last_os_error());
            break;
        }
        // println!("The syscall bytes = {}", read_bytes);
        total_read += read_bytes as usize;
        if read_bytes < current_reading as isize {
            println!("It didnt read as much as it was supposed to broski");
        }
        let initialized = unsafe {
            std::slice::from_raw_parts(buffer.as_ptr() as *const u8, read_bytes as usize)
        };

        for i in 0..=(initialized.len() - 4) {
            let value = i32::from_ne_bytes([
                initialized[i],
                initialized[i + 1],
                initialized[i + 2],
                initialized[i + 3],
            ]);
            if value == target {
                let address = start_address as usize + total_read - read_bytes as usize + i;
                // println!("Found the value at: 0x{:x}", address);
                addresses.push(address);
            }
        }
    }
    addresses
}

fn make_money(addresses: Vec<usize>, mut money_wanted: i32, pid: pid_t) {
    let mut local = Vec::new();
    let mut remote = Vec::new();
    for mut i in addresses {
        local.push(iovec {
            iov_base: (&mut money_wanted as *mut i32).cast(),
            iov_len: std::mem::size_of::<i32>(),
        });
        remote.push(iovec {
            iov_base: i as *mut _,
            iov_len: std::mem::size_of::<i32>(),
        });
    }
    let bytes = unsafe {
        process_vm_writev(
            pid,
            local.as_ptr(),
            local.len() as _,
            remote.as_ptr(),
            remote.len() as _,
            0,
        )
    };
    if bytes == -1 {
        panic!("Faking money failed");
    }
}
