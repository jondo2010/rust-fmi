//! C-API behaviour that importers such as the SIL Kit FMU Importer rely on.

use std::ffi::CString;

use fmi::fmi3::{Fmi3Res, Fmi3Status, binding};
use fmi::traits::FmiStatus;
use fmi_export::fmi3::{AppendBinary, Binary, DefaultLoggingCategory, Fmi3Common, UserModel};
use fmi_export::{FmuModel, fmi3::Model};

#[derive(FmuModel, Default, Debug)]
#[model(user_model = false)]
struct BinaryModel {
    #[variable(causality = Input, variability = Discrete, start = b"", initial = Exact)]
    rx: AppendBinary,

    #[variable(causality = Input, variability = Discrete, start = b"", initial = Exact)]
    plain: Binary,
}

impl UserModel for BinaryModel {
    type LoggingCategory = DefaultLoggingCategory;
}

fn ok(status: binding::fmi3Status) {
    assert_eq!(Fmi3Status::from(status).ok(), Ok(Fmi3Res::OK));
}

fn instantiate() -> binding::fmi3Instance {
    let inst = unsafe {
        <BinaryModel as Fmi3Common>::fmi3_instantiate_model_exchange(
            CString::new("test").unwrap().as_ptr(),
            CString::new(BinaryModel::INSTANTIATION_TOKEN)
                .unwrap()
                .as_ptr() as *mut i8,
            CString::new("path/to/fmu").unwrap().as_ptr(),
            false as _,
            true as _,
            std::ptr::null_mut(),
            None,
        )
    };
    assert!(!inst.is_null());
    inst
}

unsafe fn set(inst: binding::fmi3Instance, vr: u32, data: &[u8]) {
    let ptr = data.as_ptr();
    let size = data.len();
    ok(unsafe { <BinaryModel as Fmi3Common>::fmi3_set_binary(inst, &vr, 1, &size, &ptr, 1) });
}

/// fmi3GetBinary: the importer passes no buffers; the FMU returns pointers to its own data.
unsafe fn get(inst: binding::fmi3Instance, vr: u32) -> Vec<u8> {
    let mut size: usize = 0;
    let mut ptr: *mut binding::fmi3Byte = std::ptr::null_mut();
    ok(unsafe {
        <BinaryModel as Fmi3Common>::fmi3_get_binary(inst, &vr, 1, &mut size, &mut ptr, 1)
    });
    assert!(!ptr.is_null(), "FMU must return a pointer to its data");
    unsafe { std::slice::from_raw_parts(ptr as *const u8, size) }.to_vec()
}

#[test]
fn set_debug_logging_accepts_null_categories() {
    let inst = instantiate();
    // FMI 3.0 allows nCategories = 0 with categories = NULL.
    ok(unsafe {
        <BinaryModel as Fmi3Common>::fmi3_set_debug_logging(inst, true, 0, std::ptr::null())
    });
    unsafe { <BinaryModel as Fmi3Common>::fmi3_free_instance(inst) };
}

#[test]
fn get_binary_returns_fmu_owned_pointers_and_append_binary_accumulates() {
    let inst = instantiate();
    ok(unsafe {
        <BinaryModel as Fmi3Common>::fmi3_enter_initialization_mode(
            inst, false, 0.0, 0.0, false, 0.0,
        )
    });
    ok(unsafe { <BinaryModel as Fmi3Common>::fmi3_exit_initialization_mode(inst) });

    // VR 0 is time; rx = 1, plain = 2.
    unsafe {
        set(inst, 1, &[1, 2]);
        set(inst, 1, &[3]);
        set(inst, 2, &[1, 2]);
        set(inst, 2, &[3]);
        assert_eq!(
            get(inst, 1),
            vec![1, 2, 3],
            "AppendBinary appends on every set"
        );
        assert_eq!(get(inst, 2), vec![3], "Binary replaces on every set");

        // Larger than the first scratch buffer, to exercise the grow-and-retry path.
        let big: Vec<u8> = (0..5000u32).map(|i| i as u8).collect();
        set(inst, 2, &big);
        assert_eq!(get(inst, 2), big);

        <BinaryModel as Fmi3Common>::fmi3_free_instance(inst);
    }
}
