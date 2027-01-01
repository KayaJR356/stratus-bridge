//! Stratus+'ı Bluetooth HID aygıtları arasında bulur ve okur.
use crate::hidhide;
use std::{mem, ptr};
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Devices::HumanInterfaceDevice::*;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Storage::FileSystem::*;

const VID: u16 = 0x0111;
const PID: u16 = 0x1434;

pub struct Device {
    h: HANDLE,
    /// Gerçek kol başka programlara kapatılabildi mi?
    pub exclusive: bool,
    /// HidHide gizlemesi bu bağlantıda mı uygulandı?
    pub fresh: bool,
}

impl Drop for Device {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.h) };
    }
}

fn open(path: &[u16], access: u32, share: u32) -> Option<HANDLE> {
    let h = unsafe { CreateFileW(path.as_ptr(), access, share, ptr::null(), OPEN_EXISTING, 0, ptr::null_mut()) };
    (h != INVALID_HANDLE_VALUE).then_some(h)
}

pub fn find() -> Option<Device> {
    let (path, id) = paths().into_iter().find(|(p, _)| is_stratus(p))?;
    // Açmadan önce gizle: başka program araya girmesin
    hidhide::set_device(Some(id));
    let fresh = hidhide::sync();
    // Paylaşımsız açılırsa oyunlar gerçek kolu ayrıca okuyamaz (çift giriş olmaz).
    if let Some(h) = open(&path, GENERIC_READ, 0) {
        return Some(Device { h, exclusive: true, fresh });
    }
    open(&path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE).map(|h| Device { h, exclusive: false, fresh })
}

impl Device {
    pub fn read(&self, buf: &mut [u8]) -> Option<usize> {
        let mut n = 0;
        let ok = unsafe { ReadFile(self.h, buf.as_mut_ptr() as *mut _, buf.len() as u32, &mut n, ptr::null_mut()) };
        (ok != 0).then_some(n as usize)
    }
}

fn is_stratus(path: &[u16]) -> bool {
    // {00001812-...}: Bluetooth LE HID servisi
    if !String::from_utf16_lossy(path).to_lowercase().contains("{00001812") {
        return false;
    }
    let Some(h) = open(path, 0, FILE_SHARE_READ | FILE_SHARE_WRITE) else { return false };
    unsafe {
        let mut at: HIDD_ATTRIBUTES = mem::zeroed();
        at.Size = mem::size_of_val(&at) as u32;
        let mut pre = 0isize;
        let mut caps: HIDP_CAPS = mem::zeroed();
        let ok = HidD_GetAttributes(h, &mut at) != 0 && at.VendorID == VID && at.ProductID == PID && HidD_GetPreparsedData(h, &mut pre) != 0;
        if ok {
            HidP_GetCaps(pre, &mut caps);
            HidD_FreePreparsedData(pre);
        }
        CloseHandle(h);
        ok && caps.UsagePage == 1 && caps.Usage == 5 && caps.InputReportByteLength as usize == crate::map::REPORT_LEN
    }
}

/// (aygıt yolu, aygıt kimliği)
fn paths() -> Vec<(Vec<u16>, String)> {
    let mut out = vec![];
    unsafe {
        let mut guid = mem::zeroed();
        HidD_GetHidGuid(&mut guid);
        let set = SetupDiGetClassDevsW(&guid, ptr::null(), ptr::null_mut(), DIGCF_PRESENT | DIGCF_DEVICEINTERFACE);
        if set as isize == -1 {
            return out;
        }
        for i in 0.. {
            let mut ifd: SP_DEVICE_INTERFACE_DATA = mem::zeroed();
            ifd.cbSize = mem::size_of_val(&ifd) as u32;
            if SetupDiEnumDeviceInterfaces(set, ptr::null(), &guid, i, &mut ifd) == 0 {
                break;
            }
            let mut need = 0u32;
            SetupDiGetDeviceInterfaceDetailW(set, &ifd, ptr::null_mut(), 0, &mut need, ptr::null_mut());
            if need < 6 {
                continue;
            }
            let mut buf = vec![0u64; need as usize / 8 + 2];
            let det = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
            let mut info: SP_DEVINFO_DATA = mem::zeroed();
            info.cbSize = mem::size_of_val(&info) as u32;
            let mut id = [0u16; 512];
            (*det).cbSize = mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
            if SetupDiGetDeviceInterfaceDetailW(set, &ifd, det, need, ptr::null_mut(), &mut info) != 0
                && SetupDiGetDeviceInstanceIdW(set, &info, id.as_mut_ptr(), id.len() as u32, ptr::null_mut()) != 0
            {
                let p = ptr::addr_of!((*det).DevicePath) as *const u16;
                let mut path: Vec<u16> = (0..).map(|n| *p.add(n)).take_while(|c| *c != 0).collect();
                path.push(0);
                let end = id.iter().position(|c| *c == 0).unwrap_or(id.len());
                out.push((path, String::from_utf16_lossy(&id[..end])));
            }
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    out
}
