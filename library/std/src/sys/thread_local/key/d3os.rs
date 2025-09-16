

pub type Key = usize;
pub type Dtor = unsafe extern "C" fn(*mut u8);

pub unsafe fn set(_key: Key, _val: *mut u8) {
	todo!()
	}
#[allow(dead_code)]
pub unsafe fn get(_key: Key) -> *mut u8 {
    todo!()
}

pub fn create(_dtor: Option<Dtor>) -> Key {
	todo!()
	 }
pub unsafe fn destroy(_key: Key) {
	todo!()
}
#[allow(dead_code)]
pub unsafe fn destroy_tls() {
	todo!()
}

