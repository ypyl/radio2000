#![allow(non_snake_case, unsafe_op_in_unsafe_fn)]

use std::ffi::c_void;
use std::mem::ManuallyDrop;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::{E_FAIL, E_NOINTERFACE, E_POINTER, HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::SAFEARRAY;
use windows::Win32::System::Ole::{SafeArrayCreateVector, SafeArrayPutElement};
use windows::Win32::System::Variant::{
    VARENUM, VARIANT, VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_ARRAY, VT_I4, VT_R8,
};
use windows::Win32::UI::Accessibility::*;
use windows::core::{BOOL, GUID, HRESULT, IUnknown, IUnknown_Vtbl, Interface};

use crate::appcore::*;

static G_HWND: AtomicIsize = AtomicIsize::new(0);

#[derive(Clone)]
struct AccessSnapshot {
    model: AppModel,
    layout: Layout,
    stations: Vec<Station>,
    origin_x: i32,
    origin_y: i32,
}

static SNAPSHOT: Mutex<Option<AccessSnapshot>> = Mutex::new(None);

pub fn init(hwnd: *mut c_void) {
    G_HWND.store(hwnd as isize, Ordering::Relaxed);
    let _ = root_object();
}

pub fn publish(model: &AppModel, layout: &Layout, origin_x: i32, origin_y: i32) {
    if let Ok(mut slot) = SNAPSHOT.lock() {
        *slot = Some(AccessSnapshot {
            model: model.clone(),
            layout: *layout,
            stations: stations(),
            origin_x,
            origin_y,
        });
    }
}

fn snapshot() -> (AppModel, Layout, Vec<Station>, i32, i32) {
    if let Ok(slot) = SNAPSHOT.lock()
        && let Some(access) = slot.as_ref()
    {
        return (
            access.model.clone(),
            access.layout,
            access.stations.clone(),
            access.origin_x,
            access.origin_y,
        );
    }
    (AppModel::default(), make_layout(1.0), stations(), 0, 0)
}

fn post_access(message: u32, wparam: usize) {
    let hwnd = G_HWND.load(Ordering::Relaxed);
    if hwnd != 0 {
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                hwnd as *mut c_void,
                message,
                wparam,
                0,
            );
        }
    }
}

#[derive(Clone)]
pub struct AccessInfo {
    pub control: i32,
    pub name: String,
    pub status: String,
    pub action: String,
    pub enabled: bool,
    pub focusable: bool,
    pub focused: bool,
    pub slider: bool,
    pub value: f64,
    pub minimum: f64,
    pub maximum: f64,
    pub small_change: f64,
    pub large_change: f64,
    pub bounds: LayoutRect,
}

pub fn access_role(control: i32) -> &'static str {
    if control == volume_control() {
        "Slider"
    } else {
        "Button"
    }
}

pub fn access_info(model: &AppModel, layout: &Layout, control: i32) -> AccessInfo {
    let stations = stations();
    access_info_with_stations(model, layout, &stations, control)
}

pub fn access_info_with_stations(
    model: &AppModel,
    layout: &Layout,
    stations: &[Station],
    control: i32,
) -> AccessInfo {
    let n = stations.len() as i32;
    let centre = n;
    let volume = n + 1;
    let renew = n + 2;
    let close = n + 3;
    let mut ai = AccessInfo {
        control,
        name: String::new(),
        status: String::new(),
        action: String::new(),
        enabled: true,
        focusable: true,
        focused: model.focus_control == control,
        slider: false,
        value: 0.0,
        minimum: 0.0,
        maximum: 100.0,
        small_change: 5.0,
        large_change: 5.0,
        bounds: LayoutRect::default(),
    };
    if control == centre {
        ai.name = format!("Play or pause {}", model.centre_station());
        ai.status = model.centre_status(crate::now_ms());
        ai.action = "Pause or resume the station".into();
        ai.bounds = layout.header();
    } else if (0..n).contains(&control) {
        ai.name = stations[control as usize].name.clone();
        if model.playing == control {
            ai.status = match model.playback {
                Playback::Paused => "paused".into(),
                Playback::Playing => "playing".into(),
                Playback::Reconnecting => "reconnecting".into(),
                _ => String::new(),
            };
        } else {
            ai.status = "not playing".into();
        }
        ai.action = format!("Play {}", ai.name);
        ai.bounds = layout.visible_row_rect(control);
    } else if control == volume {
        ai.slider = true;
        ai.name = "Volume".into();
        ai.value = model.volume.clamp(0, 100) as f64;
        ai.status = format!("{}%", ai.value as i32);
        ai.action = "Set the volume from silent to full".into();
        ai.bounds = layout.volume_dial();
    } else if control == renew {
        ai.name = "Renew".into();
        ai.status = model.renew_status(crate::now_ms()).into();
        ai.action = "Refresh the station list".into();
        ai.bounds = layout.renew_button();
    } else if control == close {
        ai.name = "Close".into();
        ai.action = "Close the panel".into();
        ai.bounds = layout.close_button();
    }
    ai
}

fn variant_bool(v: bool) -> VARIANT {
    VARIANT::from(v)
}
fn variant_i32(v: i32) -> VARIANT {
    VARIANT::from(v)
}
fn variant_array_r8(values: &[f64]) -> windows::core::Result<VARIANT> {
    unsafe {
        let arr = SafeArrayCreateVector(VT_R8, 0, values.len() as u32);
        if arr.is_null() {
            return Err(E_FAIL.into());
        }
        for (i, v) in values.iter().enumerate() {
            let idx = i as i32;
            let _ = SafeArrayPutElement(arr, &idx, v as *const f64 as *const c_void);
        }
        Ok(VARIANT {
            Anonymous: VARIANT_0 {
                Anonymous: ManuallyDrop::new(VARIANT_0_0 {
                    vt: VARENUM(VT_ARRAY.0 | VT_R8.0),
                    wReserved1: 0,
                    wReserved2: 0,
                    wReserved3: 0,
                    Anonymous: VARIANT_0_0_0 { parray: arr },
                }),
            },
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AccessKind {
    Root,
    Button,
    Slider,
}

#[repr(C)]
struct AccessObject {
    simple_vtbl: &'static IRawElementProviderSimple_Vtbl,
    fragment_vtbl: &'static IRawElementProviderFragment_Vtbl,
    root_vtbl: &'static IRawElementProviderFragmentRoot_Vtbl,
    invoke_vtbl: &'static IInvokeProvider_Vtbl,
    range_vtbl: &'static IRangeValueProvider_Vtbl,
    refs: AtomicU32,
    kind: AccessKind,
    control: i32,
}

const OFF_SIMPLE: usize = std::mem::offset_of!(AccessObject, simple_vtbl);
const OFF_FRAGMENT: usize = std::mem::offset_of!(AccessObject, fragment_vtbl);
const OFF_ROOT: usize = std::mem::offset_of!(AccessObject, root_vtbl);
const OFF_INVOKE: usize = std::mem::offset_of!(AccessObject, invoke_vtbl);
const OFF_RANGE: usize = std::mem::offset_of!(AccessObject, range_vtbl);

unsafe fn obj_from<const OFFSET: usize>(this: *mut c_void) -> *mut AccessObject {
    (this as *mut u8).sub(OFFSET) as *mut AccessObject
}

unsafe fn simple_ptr(obj: *mut AccessObject) -> *mut c_void {
    std::ptr::addr_of_mut!((*obj).simple_vtbl) as *mut c_void
}
unsafe fn fragment_ptr(obj: *mut AccessObject) -> *mut c_void {
    std::ptr::addr_of_mut!((*obj).fragment_vtbl) as *mut c_void
}
unsafe fn root_field_ptr(obj: *mut AccessObject) -> *mut c_void {
    std::ptr::addr_of_mut!((*obj).root_vtbl) as *mut c_void
}
unsafe fn invoke_ptr(obj: *mut AccessObject) -> *mut c_void {
    std::ptr::addr_of_mut!((*obj).invoke_vtbl) as *mut c_void
}
unsafe fn range_ptr(obj: *mut AccessObject) -> *mut c_void {
    std::ptr::addr_of_mut!((*obj).range_vtbl) as *mut c_void
}

impl AccessObject {
    fn new(kind: AccessKind, control: i32) -> Self {
        AccessObject {
            simple_vtbl: &SIMPLE_VTBL,
            fragment_vtbl: &FRAGMENT_VTBL,
            root_vtbl: &ROOT_VTBL,
            invoke_vtbl: &INVOKE_VTBL,
            range_vtbl: &RANGE_VTBL,
            refs: AtomicU32::new(1),
            kind,
            control,
        }
    }
}

static ROOT: OnceLock<usize> = OnceLock::new();

fn root_object() -> *mut AccessObject {
    *ROOT.get_or_init(|| Box::into_raw(Box::new(AccessObject::new(AccessKind::Root, -1))) as usize)
        as *mut AccessObject
}

unsafe fn new_child(control: i32) -> *mut AccessObject {
    let kind = if control == volume_control() {
        AccessKind::Slider
    } else {
        AccessKind::Button
    };
    Box::into_raw(Box::new(AccessObject::new(kind, control)))
}

unsafe fn add_ref_obj(obj: *mut AccessObject) -> u32 {
    (*obj).refs.fetch_add(1, Ordering::Relaxed) + 1
}

unsafe fn release_obj(obj: *mut AccessObject) -> u32 {
    let prev = (*obj).refs.fetch_sub(1, Ordering::Release);
    if prev == 1 {
        if (*obj).kind != AccessKind::Root {
            drop(Box::from_raw(obj));
        }
        0
    } else {
        prev - 1
    }
}

unsafe extern "system" fn qi<const OFFSET: usize>(
    this: *mut c_void,
    iid: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    if iid.is_null() || out.is_null() {
        return E_POINTER;
    }
    let obj = obj_from::<OFFSET>(this);
    let kind = (*obj).kind;
    let iid = *iid;
    let found = if iid == IUnknown::IID || iid == IRawElementProviderSimple::IID {
        Some(simple_ptr(obj))
    } else if iid == IRawElementProviderFragment::IID {
        Some(fragment_ptr(obj))
    } else if kind == AccessKind::Root && iid == IRawElementProviderFragmentRoot::IID {
        Some(root_field_ptr(obj))
    } else if kind == AccessKind::Button && iid == IInvokeProvider::IID {
        Some(invoke_ptr(obj))
    } else if kind == AccessKind::Slider && iid == IRangeValueProvider::IID {
        Some(range_ptr(obj))
    } else {
        None
    };
    match found {
        Some(ptr) => {
            add_ref_obj(obj);
            *out = ptr;
            HRESULT(0)
        }
        None => {
            *out = null_mut();
            E_NOINTERFACE
        }
    }
}

unsafe extern "system" fn addref<const OFFSET: usize>(this: *mut c_void) -> u32 {
    add_ref_obj(obj_from::<OFFSET>(this))
}

unsafe extern "system" fn release<const OFFSET: usize>(this: *mut c_void) -> u32 {
    release_obj(obj_from::<OFFSET>(this))
}

unsafe extern "system" fn provider_options<const OFFSET: usize>(
    this: *mut c_void,
    out: *mut ProviderOptions,
) -> HRESULT {
    let _ = obj_from::<OFFSET>(this);
    if out.is_null() {
        return E_POINTER;
    }
    out.write(ProviderOptions(
        ProviderOptions_ServerSideProvider.0 | ProviderOptions_UseComThreading.0,
    ));
    HRESULT(0)
}

unsafe extern "system" fn get_pattern_provider<const OFFSET: usize>(
    this: *mut c_void,
    patternid: UIA_PATTERN_ID,
    out: *mut *mut c_void,
) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    *out = null_mut();
    let obj = obj_from::<OFFSET>(this);
    match (*obj).kind {
        AccessKind::Button if patternid == UIA_InvokePatternId => {
            add_ref_obj(obj);
            *out = invoke_ptr(obj);
        }
        AccessKind::Slider if patternid == UIA_RangeValuePatternId => {
            add_ref_obj(obj);
            *out = range_ptr(obj);
        }
        _ => {}
    }
    HRESULT(0)
}

unsafe extern "system" fn get_property_value<const OFFSET: usize>(
    this: *mut c_void,
    propertyid: UIA_PROPERTY_ID,
    out: *mut VARIANT,
) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    let obj = &*obj_from::<OFFSET>(this);
    let (model, layout, stations_snapshot, ox, oy) = snapshot();
    let id = propertyid.0;
    let value = if obj.kind == AccessKind::Root {
        match id {
            x if x == UIA_NamePropertyId.0 => VARIANT::from("radio2000"),
            x if x == UIA_ControlTypePropertyId.0 => variant_i32(UIA_PaneControlTypeId.0),
            x if x == UIA_IsEnabledPropertyId.0 => variant_bool(true),
            x if x == UIA_IsKeyboardFocusablePropertyId.0
                || x == UIA_HasKeyboardFocusPropertyId.0 =>
            {
                variant_bool(false)
            }
            x if x == UIA_IsContentElementPropertyId.0 || x == UIA_IsControlElementPropertyId.0 => {
                variant_bool(true)
            }
            x if x == UIA_BoundingRectanglePropertyId.0 => {
                let r = [
                    ox as f64,
                    oy as f64,
                    layout.width as f64,
                    layout.height as f64,
                ];
                variant_array_r8(&r).unwrap_or_default()
            }
            _ => VARIANT::default(),
        }
    } else {
        let ai = access_info_with_stations(&model, &layout, &stations_snapshot, obj.control);
        match id {
            x if x == UIA_NamePropertyId.0 => VARIANT::from(ai.name.as_str()),
            x if x == UIA_ControlTypePropertyId.0 => variant_i32(if ai.slider {
                UIA_SliderControlTypeId.0
            } else {
                UIA_ButtonControlTypeId.0
            }),
            x if x == UIA_IsEnabledPropertyId.0 => variant_bool(ai.enabled),
            x if x == UIA_IsKeyboardFocusablePropertyId.0 => variant_bool(ai.focusable),
            x if x == UIA_HasKeyboardFocusPropertyId.0 => variant_bool(ai.focused),
            x if x == UIA_IsContentElementPropertyId.0 || x == UIA_IsControlElementPropertyId.0 => {
                variant_bool(true)
            }
            x if x == UIA_IsOffscreenPropertyId.0 => variant_bool(false),
            x if x == UIA_ItemStatusPropertyId.0 => VARIANT::from(ai.status.as_str()),
            x if x == UIA_HelpTextPropertyId.0 => VARIANT::from(ai.action.as_str()),
            x if x == UIA_AutomationIdPropertyId.0 => {
                let idw = if ai.control == layout.station_count {
                    "centre".to_string()
                } else if ai.control == layout.station_count + 1 {
                    "volume".to_string()
                } else if ai.control == layout.station_count + 2 {
                    "renew".to_string()
                } else if ai.control == layout.station_count + 3 {
                    "close".to_string()
                } else {
                    format!("station-{}", ai.control)
                };
                VARIANT::from(idw.as_str())
            }
            x if x == UIA_BoundingRectanglePropertyId.0 => {
                let r = [
                    ox as f64 + ai.bounds.left as f64,
                    oy as f64 + ai.bounds.top as f64,
                    ai.bounds.width() as f64,
                    ai.bounds.height() as f64,
                ];
                variant_array_r8(&r).unwrap_or_default()
            }
            _ => VARIANT::default(),
        }
    };
    out.write(value);
    HRESULT(0)
}

unsafe extern "system" fn host_raw_element_provider<const OFFSET: usize>(
    this: *mut c_void,
    out: *mut *mut c_void,
) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    *out = null_mut();
    let obj = &*obj_from::<OFFSET>(this);
    if obj.kind != AccessKind::Root {
        return HRESULT(0);
    }
    let hwnd = G_HWND.load(Ordering::Relaxed);
    if hwnd == 0 {
        return HRESULT(0);
    }
    match UiaHostProviderFromHwnd(HWND(hwnd as *mut c_void)) {
        Ok(provider) => {
            *out = provider.into_raw();
            HRESULT(0)
        }
        Err(error) => {
            *out = null_mut();
            error.code()
        }
    }
}

unsafe extern "system" fn navigate<const OFFSET: usize>(
    this: *mut c_void,
    direction: NavigateDirection,
    out: *mut *mut c_void,
) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    *out = null_mut();
    let obj = &*obj_from::<OFFSET>(this);
    let target: Option<*mut c_void> = match obj.kind {
        AccessKind::Root => {
            if direction == NavigateDirection_FirstChild {
                Some(fragment_ptr(new_child(0)))
            } else if direction == NavigateDirection_LastChild {
                Some(fragment_ptr(new_child(control_count() - 1)))
            } else {
                None
            }
        }
        _ => {
            if direction == NavigateDirection_Parent {
                let root = root_object();
                add_ref_obj(root);
                Some(fragment_ptr(root))
            } else if direction == NavigateDirection_NextSibling
                && obj.control + 1 < control_count()
            {
                Some(fragment_ptr(new_child(obj.control + 1)))
            } else if direction == NavigateDirection_PreviousSibling && obj.control > 0 {
                Some(fragment_ptr(new_child(obj.control - 1)))
            } else {
                None
            }
        }
    };
    if let Some(ptr) = target {
        *out = ptr;
    }
    HRESULT(0)
}

unsafe extern "system" fn get_runtime_id<const OFFSET: usize>(
    this: *mut c_void,
    out: *mut *mut SAFEARRAY,
) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    *out = null_mut();
    let obj = &*obj_from::<OFFSET>(this);
    let arr = SafeArrayCreateVector(VT_I4, 0, 2);
    if arr.is_null() {
        return E_FAIL;
    }
    let mut idx = 0i32;
    let v0 = UiaAppendRuntimeId as i32;
    let _ = SafeArrayPutElement(arr, &idx, &v0 as *const i32 as *const c_void);
    idx = 1;
    let v1 = if obj.kind == AccessKind::Root {
        0i32
    } else {
        obj.control + 1
    };
    let _ = SafeArrayPutElement(arr, &idx, &v1 as *const i32 as *const c_void);
    *out = arr;
    HRESULT(0)
}

unsafe extern "system" fn bounding_rectangle<const OFFSET: usize>(
    this: *mut c_void,
    out: *mut UiaRect,
) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    let obj = &*obj_from::<OFFSET>(this);
    let (model, layout, stations_snapshot, ox, oy) = snapshot();
    if obj.kind == AccessKind::Root {
        *out = UiaRect {
            left: ox as f64,
            top: oy as f64,
            width: layout.width as f64,
            height: layout.height as f64,
        };
    } else {
        let ai = access_info_with_stations(&model, &layout, &stations_snapshot, obj.control);
        *out = UiaRect {
            left: ox as f64 + ai.bounds.left as f64,
            top: oy as f64 + ai.bounds.top as f64,
            width: ai.bounds.width() as f64,
            height: ai.bounds.height() as f64,
        };
    }
    HRESULT(0)
}

unsafe extern "system" fn get_embedded_fragment_roots<const OFFSET: usize>(
    this: *mut c_void,
    out: *mut *mut SAFEARRAY,
) -> HRESULT {
    let _ = obj_from::<OFFSET>(this);
    if out.is_null() {
        return E_POINTER;
    }
    *out = null_mut();
    HRESULT(0)
}

unsafe extern "system" fn set_focus<const OFFSET: usize>(this: *mut c_void) -> HRESULT {
    let obj = &*obj_from::<OFFSET>(this);
    if obj.kind != AccessKind::Root {
        post_access(crate::WM_ACCESS_FOCUS, obj.control as usize);
    }
    HRESULT(0)
}

unsafe extern "system" fn fragment_root<const OFFSET: usize>(
    this: *mut c_void,
    out: *mut *mut c_void,
) -> HRESULT {
    let _ = obj_from::<OFFSET>(this);
    if out.is_null() {
        return E_POINTER;
    }
    let root = root_object();
    add_ref_obj(root);
    *out = root_field_ptr(root);
    HRESULT(0)
}

unsafe extern "system" fn element_provider_from_point<const OFFSET: usize>(
    this: *mut c_void,
    x: f64,
    y: f64,
    out: *mut *mut c_void,
) -> HRESULT {
    let _ = obj_from::<OFFSET>(this);
    if out.is_null() {
        return E_POINTER;
    }
    *out = null_mut();
    let (_, layout, _, ox, oy) = snapshot();
    let hit = hit_test(&layout, x as f32 - ox as f32, y as f32 - oy as f32);
    if hit >= 0 {
        *out = fragment_ptr(new_child(hit));
    } else {
        let root = root_object();
        add_ref_obj(root);
        *out = fragment_ptr(root);
    }
    HRESULT(0)
}

unsafe extern "system" fn get_focus<const OFFSET: usize>(
    this: *mut c_void,
    out: *mut *mut c_void,
) -> HRESULT {
    let _ = obj_from::<OFFSET>(this);
    if out.is_null() {
        return E_POINTER;
    }
    *out = null_mut();
    let (model, _, _, _, _) = snapshot();
    let control = if (0..control_count()).contains(&model.focus_control) {
        model.focus_control
    } else {
        centre_control()
    };
    *out = fragment_ptr(new_child(control));
    HRESULT(0)
}

unsafe extern "system" fn invoke<const OFFSET: usize>(this: *mut c_void) -> HRESULT {
    let obj = &*obj_from::<OFFSET>(this);
    if obj.kind != AccessKind::Button {
        return E_FAIL;
    }
    post_access(crate::WM_ACCESS, obj.control as usize);
    HRESULT(0)
}

unsafe extern "system" fn set_value<const OFFSET: usize>(this: *mut c_void, val: f64) -> HRESULT {
    let obj = &*obj_from::<OFFSET>(this);
    if obj.kind != AccessKind::Slider || obj.control != volume_control() {
        return E_FAIL;
    }
    let percent = val.clamp(0.0, 100.0).round() as usize;
    post_access(crate::WM_ACCESS_VOLUME, percent);
    HRESULT(0)
}

unsafe extern "system" fn range_value<const OFFSET: usize>(
    this: *mut c_void,
    out: *mut f64,
) -> HRESULT {
    let _ = obj_from::<OFFSET>(this);
    if out.is_null() {
        return E_POINTER;
    }
    let (model, _, _, _, _) = snapshot();
    *out = model.volume.clamp(0, 100) as f64;
    HRESULT(0)
}

unsafe extern "system" fn range_is_read_only<const OFFSET: usize>(
    this: *mut c_void,
    out: *mut BOOL,
) -> HRESULT {
    let _ = obj_from::<OFFSET>(this);
    if out.is_null() {
        return E_POINTER;
    }
    *out = BOOL(0);
    HRESULT(0)
}

unsafe extern "system" fn range_constant<const OFFSET: usize>(
    this: *mut c_void,
    out: *mut f64,
    value: f64,
) -> HRESULT {
    let _ = obj_from::<OFFSET>(this);
    if out.is_null() {
        return E_POINTER;
    }
    *out = value;
    HRESULT(0)
}

unsafe extern "system" fn range_maximum<const OFFSET: usize>(
    this: *mut c_void,
    out: *mut f64,
) -> HRESULT {
    range_constant::<OFFSET>(this, out, 100.0)
}
unsafe extern "system" fn range_minimum<const OFFSET: usize>(
    this: *mut c_void,
    out: *mut f64,
) -> HRESULT {
    range_constant::<OFFSET>(this, out, 0.0)
}
unsafe extern "system" fn range_large_change<const OFFSET: usize>(
    this: *mut c_void,
    out: *mut f64,
) -> HRESULT {
    range_constant::<OFFSET>(this, out, 5.0)
}
unsafe extern "system" fn range_small_change<const OFFSET: usize>(
    this: *mut c_void,
    out: *mut f64,
) -> HRESULT {
    range_constant::<OFFSET>(this, out, 5.0)
}

const fn unknown_vtbl<const OFFSET: usize>() -> IUnknown_Vtbl {
    IUnknown_Vtbl {
        QueryInterface: qi::<OFFSET>,
        AddRef: addref::<OFFSET>,
        Release: release::<OFFSET>,
    }
}

static SIMPLE_VTBL: IRawElementProviderSimple_Vtbl = IRawElementProviderSimple_Vtbl {
    base__: unknown_vtbl::<OFF_SIMPLE>(),
    ProviderOptions: provider_options::<OFF_SIMPLE>,
    GetPatternProvider: get_pattern_provider::<OFF_SIMPLE>,
    GetPropertyValue: get_property_value::<OFF_SIMPLE>,
    HostRawElementProvider: host_raw_element_provider::<OFF_SIMPLE>,
};

static FRAGMENT_VTBL: IRawElementProviderFragment_Vtbl = IRawElementProviderFragment_Vtbl {
    base__: unknown_vtbl::<OFF_FRAGMENT>(),
    Navigate: navigate::<OFF_FRAGMENT>,
    GetRuntimeId: get_runtime_id::<OFF_FRAGMENT>,
    BoundingRectangle: bounding_rectangle::<OFF_FRAGMENT>,
    GetEmbeddedFragmentRoots: get_embedded_fragment_roots::<OFF_FRAGMENT>,
    SetFocus: set_focus::<OFF_FRAGMENT>,
    FragmentRoot: fragment_root::<OFF_FRAGMENT>,
};

static ROOT_VTBL: IRawElementProviderFragmentRoot_Vtbl = IRawElementProviderFragmentRoot_Vtbl {
    base__: unknown_vtbl::<OFF_ROOT>(),
    ElementProviderFromPoint: element_provider_from_point::<OFF_ROOT>,
    GetFocus: get_focus::<OFF_ROOT>,
};

static INVOKE_VTBL: IInvokeProvider_Vtbl = IInvokeProvider_Vtbl {
    base__: unknown_vtbl::<OFF_INVOKE>(),
    Invoke: invoke::<OFF_INVOKE>,
};

static RANGE_VTBL: IRangeValueProvider_Vtbl = IRangeValueProvider_Vtbl {
    base__: unknown_vtbl::<OFF_RANGE>(),
    SetValue: set_value::<OFF_RANGE>,
    Value: range_value::<OFF_RANGE>,
    IsReadOnly: range_is_read_only::<OFF_RANGE>,
    Maximum: range_maximum::<OFF_RANGE>,
    Minimum: range_minimum::<OFF_RANGE>,
    LargeChange: range_large_change::<OFF_RANGE>,
    SmallChange: range_small_change::<OFF_RANGE>,
};

pub fn handle_get_object(hwnd: *mut c_void, wp: usize, lp: isize) -> isize {
    unsafe {
        let raw = simple_ptr(root_object());
        if let Some(provider) = IRawElementProviderSimple::from_raw_borrowed(&raw) {
            UiaReturnRawElementProvider(HWND(hwnd), WPARAM(wp), LPARAM(lp), provider).0
        } else {
            0
        }
    }
}

#[cfg(test)]
pub(crate) unsafe fn provider_self_test() -> Result<(), String> {
    let root = root_object();
    let root_simple = simple_ptr(root);
    let mut out = null_mut();
    if qi::<OFF_SIMPLE>(root_simple, &IUnknown::IID, &mut out).0 != 0 || out != root_simple {
        return Err("root does not answer IUnknown".into());
    }
    release_obj(root);
    out = null_mut();
    if qi::<OFF_SIMPLE>(root_simple, &IRawElementProviderFragmentRoot::IID, &mut out).0 != 0
        || out != root_field_ptr(root)
    {
        return Err("root does not answer the fragment root".into());
    }
    release_obj(root);
    out = std::ptr::dangling_mut();
    if qi::<OFF_SIMPLE>(root_simple, &IInvokeProvider::IID, &mut out) != E_NOINTERFACE
        || !out.is_null()
    {
        return Err("root must not answer the invoke pattern".into());
    }
    out = std::ptr::dangling_mut();
    if get_pattern_provider::<OFF_SIMPLE>(root_simple, UIA_InvokePatternId, &mut out).0 != 0
        || !out.is_null()
    {
        return Err("root pattern provider must return S_OK null".into());
    }
    out = std::ptr::dangling_mut();
    if host_raw_element_provider::<OFF_SIMPLE>(root_simple, &mut out).0 != 0 || !out.is_null() {
        return Err("root host provider without a window must be S_OK null".into());
    }

    let button = new_child(0);
    let button_simple = simple_ptr(button);
    if qi::<OFF_SIMPLE>(button_simple, &IInvokeProvider::IID, &mut out).0 != 0 {
        return Err("button does not answer invoke".into());
    }
    release_obj(button);
    out = std::ptr::dangling_mut();
    if qi::<OFF_SIMPLE>(
        button_simple,
        &IRawElementProviderFragmentRoot::IID,
        &mut out,
    ) != E_NOINTERFACE
        || !out.is_null()
    {
        return Err("button must not answer the fragment root".into());
    }
    out = std::ptr::dangling_mut();
    if qi::<OFF_SIMPLE>(button_simple, &IRangeValueProvider::IID, &mut out) != E_NOINTERFACE
        || !out.is_null()
    {
        return Err("button must not answer the range pattern".into());
    }

    let mut pattern = null_mut();
    if get_pattern_provider::<OFF_SIMPLE>(button_simple, UIA_InvokePatternId, &mut pattern).0 != 0
        || pattern.is_null()
    {
        return Err("button invoke pattern was not returned".into());
    }
    release_obj(button);
    pattern = std::ptr::dangling_mut();
    if get_pattern_provider::<OFF_SIMPLE>(button_simple, UIA_RangeValuePatternId, &mut pattern).0
        != 0
        || !pattern.is_null()
    {
        return Err("button unsupported pattern must be S_OK null".into());
    }

    let mut sibling = std::ptr::dangling_mut();
    if navigate::<OFF_FRAGMENT>(
        fragment_ptr(button),
        NavigateDirection_PreviousSibling,
        &mut sibling,
    )
    .0 != 0
        || !sibling.is_null()
    {
        return Err("first station has no previous sibling".into());
    }
    let mut next = null_mut();
    if navigate::<OFF_FRAGMENT>(
        fragment_ptr(button),
        NavigateDirection_NextSibling,
        &mut next,
    )
    .0 != 0
        || next.is_null()
    {
        return Err("station 0 must have a next sibling".into());
    }
    release_obj(obj_from::<OFF_FRAGMENT>(next));
    let mut host = std::ptr::dangling_mut();
    if host_raw_element_provider::<OFF_SIMPLE>(button_simple, &mut host).0 != 0 || !host.is_null() {
        return Err("child host provider must be S_OK null".into());
    }
    if set_value::<OFF_SIMPLE>(button_simple, 50.0) != E_FAIL {
        return Err("range set on a button must fail".into());
    }
    release_obj(button);

    let mut last = null_mut();
    if navigate::<OFF_FRAGMENT>(fragment_ptr(root), NavigateDirection_LastChild, &mut last).0 != 0
        || last.is_null()
    {
        return Err("root must have a last child".into());
    }
    let last_obj = obj_from::<OFF_FRAGMENT>(last);
    if (*last_obj).kind != AccessKind::Button || (*last_obj).control != close_control() {
        return Err("last child must be the close button".into());
    }
    release_obj(last_obj);

    let slider = new_child(volume_control());
    let slider_simple = simple_ptr(slider);
    out = std::ptr::dangling_mut();
    if qi::<OFF_SIMPLE>(slider_simple, &IInvokeProvider::IID, &mut out) != E_NOINTERFACE
        || !out.is_null()
    {
        return Err("slider must not answer invoke".into());
    }
    if set_value::<OFF_RANGE>(range_ptr(slider), 150.0).0 != 0 {
        return Err("slider set value failed".into());
    }
    let mut value = -1.0f64;
    if range_value::<OFF_RANGE>(range_ptr(slider), &mut value).0 != 0
        || !(0.0..=100.0).contains(&value)
    {
        return Err("slider value is outside its range".into());
    }
    release_obj(slider);
    Ok(())
}
