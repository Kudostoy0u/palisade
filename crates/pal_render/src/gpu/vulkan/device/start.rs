//! From nothing to a device: loader, instance, validation, choice of the card, features. No window system is involved.
//! What the renderer needs is one table, [`choose_features`]; what is missing there is reported in one error, all of it.
use super::memory::Memory;
use super::queue::Parts;
use ash::vk;
use std::ffi::{c_void, CStr, CString};
use std::sync::atomic::{AtomicUsize, Ordering};

const VERSION: u32 = vk::API_VERSION_1_3;
const LAYER: &CStr = c"VK_LAYER_KHRONOS_validation";

/// The device and what is known about it.
pub struct Started {
    pub parts: Parts,
    pub phys: vk::PhysicalDevice,
    pub limits: vk::PhysicalDeviceLimits,
    /// nanoseconds of one step of a timestamp, 0 = the queue has no timestamps
    pub tick_ns: f32,
    /// VK_KHR_dynamic_rendering_local_read is switched on
    pub local_read: bool,
    /// names for the validation layer's messages
    pub names: Option<ash::ext::debug_utils::Device>,
}

pub fn start() -> Result<Started, String> {
    // SAFETY: the system's own Vulkan loader; its initialisers are safe to run.
    let entry = unsafe { ash::Entry::load() }.map_err(|e| format!("no Vulkan loader (libvulkan.so.1): {e}"))?;
    // SAFETY: a plain query.
    let has = unsafe { entry.try_enumerate_instance_version() }.map_err(|e| format!("Vulkan version: {e}"))?;
    let has = has.unwrap_or(vk::API_VERSION_1_0);
    if has < VERSION {
        return Err(format!("the Vulkan loader is {}, 1.3 is needed", version(has)));
    }
    let validate = std::env::var("PAL_VK_VALIDATE").is_ok_and(|v| v != "0" && !v.is_empty());
    let instance = new_instance(&entry, validate)?;
    let mut messenger = None;
    let made = if validate { listen(&entry, &instance).map(|m| messenger = Some(m)) } else { Ok(()) };
    match made.and_then(|()| new_device(&instance, validate)) {
        Ok(d) => {
            let (raw, family, queue, timeline, memory) = d.device;
            let parts = Parts { entry, instance, messenger, raw, family, queue, timeline, memory };
            Ok(Started {
                parts,
                phys: d.phys,
                limits: d.limits,
                tick_ns: d.tick_ns,
                local_read: d.local_read,
                names: d.names,
            })
        }
        Err(e) => {
            // SAFETY: no device was made from the instance, or it is destroyed already.
            unsafe {
                if let Some((debug, m)) = messenger {
                    debug.destroy_debug_utils_messenger(m, None)
                }
                instance.destroy_instance(None)
            }
            Err(e)
        }
    }
}

pub fn version(v: u32) -> String {
    format!("{}.{}.{}", vk::api_version_major(v), vk::api_version_minor(v), vk::api_version_patch(v))
}

/// Text of a fixed-size C string of the driver.
fn text<E>(s: Result<&CStr, E>) -> String {
    s.map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

// ---------- instance and validation ----------

fn new_instance(entry: &ash::Entry, validate: bool) -> Result<ash::Instance, String> {
    let app = vk::ApplicationInfo::default()
        .application_name(c"Palisade")
        .engine_name(c"Palisade")
        .api_version(VERSION);
    let mut info = vk::InstanceCreateInfo::default().application_info(&app);
    let layers = [LAYER.as_ptr()];
    let extensions = [ash::ext::debug_utils::NAME.as_ptr(), ash::ext::validation_features::NAME.as_ptr()];
    let on = [vk::ValidationFeatureEnableEXT::SYNCHRONIZATION_VALIDATION];
    let mut features = vk::ValidationFeaturesEXT::default().enabled_validation_features(&on);
    let mut messages = wanted_messages();
    if validate {
        // SAFETY: a plain query.
        let there = unsafe { entry.enumerate_instance_layer_properties() }.map_err(|e| format!("layers: {e}"))?;
        if !there.iter().any(|l| l.layer_name_as_c_str() == Ok(LAYER)) {
            return Err("PAL_VK_VALIDATE is set, but VK_LAYER_KHRONOS_validation is not installed".into());
        }
        info = info
            .enabled_layer_names(&layers)
            .enabled_extension_names(&extensions)
            .push_next(&mut features)
            .push_next(&mut messages);
    }
    // SAFETY: all names and structures live until the call returns; both extensions belong to the layer that is switched on with them.
    unsafe { entry.create_instance(&info, None) }.map_err(|e| format!("Vulkan instance: {e} (is a driver installed?)"))
}

fn wanted_messages() -> vk::DebugUtilsMessengerCreateInfoEXT<'static> {
    use vk::{DebugUtilsMessageSeverityFlagsEXT as S, DebugUtilsMessageTypeFlagsEXT as T};
    vk::DebugUtilsMessengerCreateInfoEXT::default()
        .message_severity(S::WARNING | S::ERROR)
        .message_type(T::VALIDATION | T::GENERAL)
        .pfn_user_callback(Some(on_message))
}

type Messenger = (ash::ext::debug_utils::Instance, vk::DebugUtilsMessengerEXT);

fn listen(entry: &ash::Entry, instance: &ash::Instance) -> Result<Messenger, String> {
    let debug = ash::ext::debug_utils::Instance::new(entry, instance);
    // SAFETY: the extension is on; `on_message` is a plain function that touches only counters and stderr.
    let m = unsafe { debug.create_debug_utils_messenger(&wanted_messages(), None) };
    m.map(|m| (debug, m)).map_err(|e| format!("messenger: {e}"))
}

static MESSAGES: AtomicUsize = AtomicUsize::new(0);
static TOO_OLD: AtomicUsize = AtomicUsize::new(0);

/// Messages of the validation layer since the start, without those counted by [`validation_too_old`].
pub fn validation_messages() -> usize {
    MESSAGES.load(Ordering::Relaxed)
}

/// Messages left out because the layer is older than an extension in use, see [`is_too_old`].
pub fn validation_too_old() -> usize {
    TOO_OLD.load(Ordering::Relaxed)
}

/// The installed layer (1.3.275) does not know VK_KHR_dynamic_rendering_local_read (tested: the name is not in the file). It complains
/// that the chain of VkDeviceCreateInfo holds a structure of unknown type, and names the number. Only that message is left out.
fn is_too_old(id: &str, message: &str) -> bool {
    let kind = vk::StructureType::PHYSICAL_DEVICE_DYNAMIC_RENDERING_LOCAL_READ_FEATURES_KHR.as_raw();
    id == "VUID-VkDeviceCreateInfo-pNext-pNext" && message.contains(&kind.to_string())
}

unsafe extern "system" fn on_message(
    _severity: vk::DebugUtilsMessageSeverityFlagsEXT,
    kind: vk::DebugUtilsMessageTypeFlagsEXT,
    data: *const vk::DebugUtilsMessengerCallbackDataEXT<'_>,
    _user: *mut c_void,
) -> vk::Bool32 {
    // SAFETY: Vulkan passes a valid structure or nothing; its strings end with zero and live during the call.
    let (id, message) = unsafe {
        let Some(d) = data.as_ref() else { return vk::FALSE };
        let string = |p: *const std::ffi::c_char| {
            if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() }
        };
        (string(d.p_message_id_name), string(d.p_message))
    };
    if !kind.contains(vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION) {
        eprintln!("vulkan: {message}")
    } else if is_too_old(&id, &message) {
        TOO_OLD.fetch_add(1, Ordering::Relaxed);
    } else {
        MESSAGES.fetch_add(1, Ordering::Relaxed);
        eprintln!("VALIDATION {id}: {message}")
    }
    // never stop the call that caused it
    vk::FALSE
}

// ---------- the card ----------

struct NewDevice {
    device: (ash::Device, u32, vk::Queue, vk::Semaphore, Memory),
    phys: vk::PhysicalDevice,
    limits: vk::PhysicalDeviceLimits,
    tick_ns: f32,
    local_read: bool,
    names: Option<ash::ext::debug_utils::Device>,
}

/// The features this renderer uses, in the structures that Vulkan wants.
#[derive(Default)]
struct Features {
    core: vk::PhysicalDeviceFeatures,
    v11: vk::PhysicalDeviceVulkan11Features<'static>,
    v12: vk::PhysicalDeviceVulkan12Features<'static>,
    v13: vk::PhysicalDeviceVulkan13Features<'static>,
    state3: vk::PhysicalDeviceExtendedDynamicState3FeaturesEXT<'static>,
}

/// A card and what was found out about it.
struct Card {
    phys: vk::PhysicalDevice,
    name: String,
    driver: String,
    props: vk::PhysicalDeviceProperties,
    family: u32,
    /// bits of a timestamp of that queue family, 0 = none
    clock_bits: u32,
    on: Features,
    local_read: bool,
    missing: Vec<String>,
}

/// Switches on in `$on` what `$have` has. `$else` gets the name of what it has not.
macro_rules! switch_on {
    ($have:expr, $on:expr, $else:expr, $($f:ident),+) => {
        $(if $have.$f == vk::TRUE { $on.$f = vk::TRUE } else { $else(stringify!($f)) })+
    };
}

/// Takes what is needed (or notes that it is missing), and what shaders or timers can use where the card has it.
fn choose_features(have: &Features, missing: &mut Vec<String>) -> Features {
    let mut on = Features::default();
    let mut need = |f: &str| missing.push(f.to_string());
    switch_on!(have.core, on.core, need, sampler_anisotropy, texture_compression_bc, depth_clamp, depth_bias_clamp);
    switch_on!(have.core, on.core, need, independent_blend, shader_int16);
    switch_on!(have.v11, on.v11, need, storage_buffer16_bit_access, uniform_and_storage_buffer16_bit_access);
    switch_on!(have.v12, on.v12, need, scalar_block_layout, shader_float16, timeline_semaphore);
    switch_on!(have.v13, on.v13, need, dynamic_rendering, synchronization2, maintenance4);
    switch_on!(have.v13, on.v13, need, shader_demote_to_helper_invocation);
    switch_on!(have.state3, on.state3, need, extended_dynamic_state3_depth_clamp_enable);
    // Storage buffers that a vertex or fragment shader does not declare read-only need the first two.
    let skip = |_: &str| ();
    switch_on!(have.core, on.core, skip, vertex_pipeline_stores_and_atomics, fragment_stores_and_atomics);
    switch_on!(have.core, on.core, skip, shader_storage_image_extended_formats);
    switch_on!(have.core, on.core, skip, shader_storage_image_read_without_format);
    switch_on!(have.core, on.core, skip, shader_storage_image_write_without_format);
    switch_on!(have.v11, on.v11, skip, shader_draw_parameters);
    switch_on!(have.v12, on.v12, skip, host_query_reset, descriptor_binding_partially_bound);
    on
}

/// Asks one card for everything. `None`: it cannot draw at all.
fn look_at(instance: &ash::Instance, phys: vk::PhysicalDevice) -> Option<Card> {
    use vk::QueueFlags as Q;
    // SAFETY: `phys` was listed by this instance; these are plain queries.
    let (props, families, extensions) = unsafe {
        (
            instance.get_physical_device_properties(phys),
            instance.get_physical_device_queue_family_properties(phys),
            instance.enumerate_device_extension_properties(phys).unwrap_or_default(),
        )
    };
    let family = families.iter().position(|f| f.queue_flags.contains(Q::GRAPHICS | Q::COMPUTE))?;
    let clock_bits = families.get(family).map_or(0, |f| f.timestamp_valid_bits);
    let has = |name: &CStr| extensions.iter().any(|e| e.extension_name_as_c_str() == Ok(name));
    let mut missing = vec![];
    let mut driver = String::new();
    let mut on = Features::default();
    if props.api_version < VERSION {
        missing.push(format!("Vulkan 1.3 (has {})", version(props.api_version)))
    } else {
        let mut d = vk::PhysicalDeviceDriverProperties::default();
        let mut have = Features::default();
        let mut all = vk::PhysicalDeviceFeatures2::default()
            .push_next(&mut have.v11)
            .push_next(&mut have.v12)
            .push_next(&mut have.v13);
        if has(ash::ext::extended_dynamic_state3::NAME) {
            all = all.push_next(&mut have.state3)
        } else {
            missing.push("VK_EXT_extended_dynamic_state3".into())
        }
        // SAFETY: the card knows Vulkan 1.3, so also these structures; the last one only when its extension is there.
        unsafe {
            instance.get_physical_device_features2(phys, &mut all);
            instance
                .get_physical_device_properties2(phys, &mut vk::PhysicalDeviceProperties2::default().push_next(&mut d))
        };
        have.core = all.features;
        on = choose_features(&have, &mut missing);
        driver = format!("{} {}", text(d.driver_name_as_c_str()), text(d.driver_info_as_c_str()));
    }
    Some(Card {
        phys,
        name: text(props.device_name_as_c_str()),
        driver,
        props,
        family: family as u32,
        clock_bits,
        on,
        // A card with this extension must have its only feature, so it is not asked for; an old validation layer would complain.
        local_read: has(ash::khr::dynamic_rendering_local_read::NAME),
        missing,
    })
}

/// The best card: one that can do everything, then a real one. `PAL_GPU` = part of a name leaves only those.
fn choose(instance: &ash::Instance) -> Result<Card, String> {
    // SAFETY: a plain query.
    let all = unsafe { instance.enumerate_physical_devices() }.map_err(|e| format!("graphics cards: {e}"))?;
    let mut cards: Vec<Card> = all.into_iter().filter_map(|p| look_at(instance, p)).collect();
    let names = cards.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ");
    let wish = std::env::var("PAL_GPU").unwrap_or_default().to_lowercase();
    cards.retain(|c| c.name.to_lowercase().contains(&wish));
    let kind = |c: &Card| match c.props.device_type {
        vk::PhysicalDeviceType::DISCRETE_GPU => 0,
        vk::PhysicalDeviceType::INTEGRATED_GPU => 1,
        vk::PhysicalDeviceType::VIRTUAL_GPU => 2,
        _ => 3,
    };
    let best = cards.into_iter().min_by_key(|c| (!c.missing.is_empty(), kind(c)));
    let card = best.ok_or_else(|| match (names.is_empty(), wish.is_empty()) {
        (true, _) => "Vulkan found no graphics card".to_string(),
        (_, true) => format!("no card can be used: {names}"),
        _ => format!("PAL_GPU={wish} fits none of: {names}"),
    })?;
    if !card.missing.is_empty() {
        return Err(format!("{} ({}) lacks: {}", card.name, card.driver, card.missing.join(", ")));
    }
    Ok(card)
}

fn new_device(instance: &ash::Instance, validate: bool) -> Result<NewDevice, String> {
    let mut card = choose(instance)?;
    let priority = [1.0f32];
    let queues = [vk::DeviceQueueCreateInfo::default().queue_family_index(card.family).queue_priorities(&priority)];
    let mut extensions = vec![ash::ext::extended_dynamic_state3::NAME.as_ptr()];
    let mut local = vk::PhysicalDeviceDynamicRenderingLocalReadFeaturesKHR::default().dynamic_rendering_local_read(true);
    let mut info = vk::DeviceCreateInfo::default()
        .queue_create_infos(&queues)
        .enabled_features(&card.on.core)
        .push_next(&mut card.on.v11)
        .push_next(&mut card.on.v12)
        .push_next(&mut card.on.v13)
        .push_next(&mut card.on.state3);
    if card.local_read {
        extensions.push(ash::khr::dynamic_rendering_local_read::NAME.as_ptr());
        info = info.push_next(&mut local)
    }
    let info = info.enabled_extension_names(&extensions);
    // SAFETY: only features and extensions that this card listed; everything lives until the call returns.
    let raw = unsafe { instance.create_device(card.phys, &info, None) }.map_err(|e| format!("{}: {e}", card.name))?;
    let mut timeline = vk::SemaphoreTypeCreateInfo::default().semaphore_type(vk::SemaphoreType::TIMELINE);
    // SAFETY: the feature is on; the queue was asked for above; the memory query is a plain one.
    let (queue, semaphore, memory) = unsafe {
        let info = vk::SemaphoreCreateInfo::default().push_next(&mut timeline);
        (
            raw.get_device_queue(card.family, 0),
            raw.create_semaphore(&info, None),
            instance.get_physical_device_memory_properties(card.phys),
        )
    };
    let semaphore = match semaphore {
        Ok(s) => s,
        Err(e) => {
            // SAFETY: nothing was made from the device yet.
            unsafe { raw.destroy_device(None) };
            return Err(format!("timeline: {e}"));
        }
    };
    let api = version(card.props.api_version);
    let local = if card.local_read { "yes" } else { "NO" };
    eprintln!("vulkan: {}, {}, Vulkan {api}, local read: {local}", card.name, card.driver);
    Ok(NewDevice {
        names: validate.then(|| ash::ext::debug_utils::Device::new(instance, &raw)),
        device: (raw, card.family, queue, semaphore, Memory::new(memory)),
        phys: card.phys,
        limits: card.props.limits,
        tick_ns: if card.clock_bits == 0 { 0.0 } else { card.props.limits.timestamp_period },
        local_read: card.local_read,
    })
}

/// Gives a Vulkan object a name for the messages of the validation layer.
pub fn name<T: vk::Handle>(names: &Option<ash::ext::debug_utils::Device>, thing: T, label: &str) {
    let (Some(d), Ok(label)) = (names, CString::new(label)) else { return };
    let info = vk::DebugUtilsObjectNameInfoEXT::default().object_handle(thing).object_name(&label);
    // SAFETY: the object is alive and used by this thread only (it was just made). A name that fails does no harm.
    let _ = unsafe { d.set_debug_utils_object_name(&info) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_features_are_all_named() {
        let mut have = Features::default();
        have.core.depth_clamp = vk::TRUE;
        have.v13.dynamic_rendering = vk::TRUE;
        let mut missing = vec![];
        let on = choose_features(&have, &mut missing);
        assert_eq!((on.core.depth_clamp, on.v13.dynamic_rendering), (vk::TRUE, vk::TRUE));
        assert!(!missing.iter().any(|m| m == "depth_clamp" || m == "dynamic_rendering"));
        for m in ["texture_compression_bc", "scalar_block_layout", "extended_dynamic_state3_depth_clamp_enable"] {
            assert!(missing.iter().any(|x| x == m), "{m}")
        }
        assert!(!missing.iter().any(|m| m == "host_query_reset"), "wishes are not demands");
    }

    #[test]
    fn only_the_old_layers_one_message_is_left_out() {
        let id = "VUID-VkDeviceCreateInfo-pNext-pNext";
        assert!(is_too_old(id, "chain includes a structure with unknown VkStructureType (1000232000)"));
        assert!(!is_too_old(id, "chain includes a structure with unknown VkStructureType (1000232001)"));
        assert!(!is_too_old("VUID-VkGraphicsPipelineCreateInfo-renderPass-06061", "1000232000"));
    }
}
