use std::ffi::CString;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::mem;
use std::ptr;

const PAGE_READWRITE: u32 = 0x04;
const FILE_MAP_ALL_ACCESS: u32 = 0x0001 | 0x0002 | 0x0004 | 0x0008 | 0x0010 | 0x0020;
const INVALID_HANDLE_VALUE: isize = -1;
const MAGIC: i32 = 0x464C4546;

extern "system" {
    fn CreateFileMappingA(hFile: isize, lp: *mut std::ffi::c_void, flProtect: u32, high: u32, low: u32, name: *const std::ffi::c_char) -> isize;
    fn MapViewOfFile(h: isize, access: u32, high: u32, low: u32, size: usize) -> *mut std::ffi::c_void;
    fn UnmapViewOfFile(addr: *const std::ffi::c_void) -> i32;
    fn CloseHandle(h: isize) -> i32;
    fn GetLastError() -> u32;
}

#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct SharedMessageHeader { pub message_id: i32, pub msg_type: i32, pub timestamp: i64, pub data: [u8; 256] }

#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct BinaryMessageHeader { pub magic: i32, pub version: i16, pub payload_len: i16 }

fn create_shared_memory(name: &str, size: usize) -> Result<*mut u8, String> {
    let c = CString::new(name).unwrap();
    unsafe {
        let h = CreateFileMappingA(INVALID_HANDLE_VALUE, std::ptr::null_mut(), PAGE_READWRITE, 0, size as u32, c.as_ptr());
        if h == 0 { return Err(format!("CreateFileMapping failed ({})", unsafe { GetLastError() })); }
        let p = MapViewOfFile(h, FILE_MAP_ALL_ACCESS, 0, 0, size);
        CloseHandle(h);
        if p.is_null() { return Err(format!("MapViewOfFile failed ({})", unsafe { GetLastError() })); }
        Ok(p as *mut u8)
    }
}

fn cleanup_shared_memory(p: *mut u8) { unsafe { UnmapViewOfFile(p as *const std::ffi::c_void); } }

fn write_shared_memory(p: *mut u8, data: &[u8]) { unsafe { ptr::copy_nonoverlapping(data.as_ptr(), p, data.len()); } }

fn read_shared_memory(p: *const u8, buf: &mut [u8]) { unsafe { ptr::copy_nonoverlapping(p, buf.as_mut_ptr(), buf.len()); } }

fn write_binary(filename: &str, data: &[u8]) -> Result<(), String> {
    let mut f = OpenOptions::new().write(true).create(true).truncate(true).open(filename).map_err(|e| format!("Failed: {}", e))?;
    f.write_all(data).map_err(|e| format!("Write: {}", e))?;
    Ok(())
}

fn read_binary(filename: &str, size: usize) -> Result<Vec<u8>, String> {
    let mut f = File::open(filename).map_err(|e| format!("Failed: {}", e))?;
    let mut b = vec![0u8; size];
    let n = f.read(&mut b).map_err(|e| format!("Read: {}", e))?;
    if n != size { return Err(format!("Expected {}, got {}", size, n)); }
    Ok(b)
}

fn example_binary_protocol() {
    let h = BinaryMessageHeader { magic: MAGIC, version: 1, payload_len: 16 };
    let hs = mem::size_of::<BinaryMessageHeader>();
    let ts = hs + h.payload_len as usize;
    let mut buf = vec![0u8; ts];
    unsafe { ptr::copy_nonoverlapping(&h as *const BinaryMessageHeader as *const u8, buf.as_mut_ptr(), hs); }
    for b in buf.iter_mut().skip(hs) { *b = 0xAA; }
    let path = "c:\\users\\adv\\documents\\protocol.bin";
    if write_binary(path, &buf).is_ok() { println!("Wrote binary protocol message ({} bytes)", ts); }
    else { eprintln!("Failed to write binary protocol message"); }
}

fn main() {
    println!("=== Rust IPC Communication Demo ===");
    println!();
    println!("1. Shared Memory IPC:");
    println!();
    println!("2. Raw Binary Communication:");
    println!();
    println!("3. Binary Protocol (Erlang-compatible):");
    example_binary_protocol();
    println!();
    println!("=== Demo Complete ===");
}
