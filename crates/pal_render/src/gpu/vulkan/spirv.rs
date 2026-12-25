//! Reads out of a compiled shader (SPIR-V) what the pipelines need to know: entry points, resources with their set and number, switches, targets written.
//! Only declarations are read, never code. Broken input gives an error, never a panic.
use std::collections::HashMap;

/// What a resource is for the descriptor set.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Kind {
    Uniform,
    Storage,
    Sampled,
    StorageImage,
    Sampler,
    /// a colour target of the running pass that the shader reads (input attachment)
    Tile,
}

/// Shape of an image. `Shadow...`: made for comparing depth.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum View {
    Flat,
    Array,
    Volume,
    Shadow,
    ShadowArray,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Resource {
    pub set: u32,
    pub binding: u32,
    pub kind: Kind,
    /// elements of an array of resources, 1 for a single one
    pub count: u32,
    /// bytes of a uniform block, 0 for everything else
    pub size: u32,
    /// for [`Kind::Tile`]: the number of the target
    pub attachment: Option<u32>,
    /// shape of an image, `None` for everything else
    pub view: Option<View>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Vertex,
    Fragment,
    Compute,
    Other(u32),
}

#[derive(Clone, Debug, Default)]
pub struct Reflection {
    pub entries: Vec<(Stage, String)>,
    /// by set and binding
    pub resources: Vec<Resource>,
    /// numbers of the specialisation constants, ascending
    pub constants: Vec<u32>,
    /// bit n: the entry point has an output at location n (fragment: it writes colour target n)
    pub outputs: u32,
    /// abilities of the card the shader asks for, by number
    pub capabilities: Vec<u32>,
}

const MAGIC: u32 = 0x0723_0203;
const HEADER: usize = 5;
/// Types nested deeper than this are refused; ours have three levels.
const MAX_DEPTH: u32 = 16;

/// Operation numbers of the SPIR-V specification, section 3.
mod op {
    pub const ENTRY_POINT: u32 = 15;
    pub const CAPABILITY: u32 = 17;
    pub const TYPE_INT: u32 = 21;
    pub const TYPE_FLOAT: u32 = 22;
    pub const TYPE_VECTOR: u32 = 23;
    pub const TYPE_MATRIX: u32 = 24;
    pub const TYPE_IMAGE: u32 = 25;
    pub const TYPE_SAMPLER: u32 = 26;
    pub const TYPE_ARRAY: u32 = 28;
    pub const TYPE_RUNTIME_ARRAY: u32 = 29;
    pub const TYPE_STRUCT: u32 = 30;
    pub const TYPE_POINTER: u32 = 32;
    pub const CONSTANT: u32 = 43;
    pub const FUNCTION: u32 = 54;
    pub const VARIABLE: u32 = 59;
    pub const DECORATE: u32 = 71;
    pub const MEMBER_DECORATE: u32 = 72;
}
mod deco {
    pub const SPEC_ID: u32 = 1;
    pub const BUFFER_BLOCK: u32 = 3;
    pub const ARRAY_STRIDE: u32 = 6;
    pub const MATRIX_STRIDE: u32 = 7;
    pub const LOCATION: u32 = 30;
    pub const BINDING: u32 = 33;
    pub const SET: u32 = 34;
    pub const OFFSET: u32 = 35;
    pub const INPUT_ATTACHMENT: u32 = 43;
}
mod storage {
    pub const UNIFORM_CONSTANT: u32 = 0;
    pub const UNIFORM: u32 = 2;
    pub const OUTPUT: u32 = 3;
    pub const STORAGE_BUFFER: u32 = 12;
}
/// `Dim` of images: flat, volume, reads the running pass.
const DIM_2D: u32 = 1;
const DIM_3D: u32 = 2;
const DIM_SUBPASS: u32 = 6;

#[derive(Clone, Copy)]
enum Type<'a> {
    /// bytes
    Scalar(u32),
    Vector { of: u32, n: u32 },
    Matrix { column: u32, n: u32 },
    Image { dim: u32, depth: u32, arrayed: u32, sampled: u32 },
    Sampler,
    /// `n`: id of a constant
    Array { of: u32, n: u32 },
    Endless,
    Struct(&'a [u32]),
    Pointer(u32),
}

#[derive(Default)]
struct Parsed<'a> {
    types: HashMap<u32, Type<'a>>,
    constants: HashMap<u32, u32>,
    /// (id, decoration) -> first number behind it
    decorations: HashMap<(u32, u32), u32>,
    /// (struct, member, decoration) -> number
    members: HashMap<(u32, u32, u32), u32>,
    /// type, id, storage class
    variables: Vec<(u32, u32, u32)>,
}

/// The 32-bit words of a file.
pub fn words(bytes: &[u8]) -> Result<Vec<u32>, String> {
    if bytes.len() % 4 != 0 || bytes.len() < HEADER * 4 {
        return Err(format!("not SPIR-V: {} bytes", bytes.len()));
    }
    let w: Vec<u32> = bytes.chunks_exact(4).filter_map(|c| c.try_into().ok()).map(u32::from_le_bytes).collect();
    if w.first() != Some(&MAGIC) {
        return Err("not SPIR-V: wrong first word".into());
    }
    Ok(w)
}

/// Text in SPIR-V: four bytes per word, closed by a zero.
fn text(words: &[u32]) -> String {
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).take_while(|b| *b != 0).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The number behind a decoration, 0 for one that has none.
fn first(more: &[u32]) -> u32 {
    more.first().copied().unwrap_or(0)
}

pub fn reflect(words: &[u32]) -> Result<Reflection, String> {
    if words.first() != Some(&MAGIC) {
        return Err("not SPIR-V: wrong first word".into());
    }
    let mut out = Reflection::default();
    let mut p = Parsed::default();
    let mut rest = words.get(HEADER..).ok_or("SPIR-V ends in its header")?;
    while let Some(head) = rest.first() {
        let len = (head >> 16) as usize;
        let a = rest.get(1..len).ok_or("SPIR-V: an instruction runs over the end")?;
        rest = &rest[len..];
        match (head & 0xffff, a) {
            // everything declared comes before the first function
            (op::FUNCTION, _) => break,
            (op::CAPABILITY, [c]) => out.capabilities.push(*c),
            (op::ENTRY_POINT, [model, _, name @ ..]) => out.entries.push((stage(*model), text(name))),
            (op::TYPE_INT | op::TYPE_FLOAT, [id, bits, ..]) => drop(p.types.insert(*id, Type::Scalar(bits / 8))),
            (op::TYPE_VECTOR, [id, of, n]) => drop(p.types.insert(*id, Type::Vector { of: *of, n: *n })),
            (op::TYPE_MATRIX, [id, column, n]) => drop(p.types.insert(*id, Type::Matrix { column: *column, n: *n })),
            (op::TYPE_IMAGE, [id, _, dim, depth, arrayed, _, sampled, ..]) => {
                p.types.insert(*id, Type::Image { dim: *dim, depth: *depth, arrayed: *arrayed, sampled: *sampled });
            }
            (op::TYPE_SAMPLER, [id]) => drop(p.types.insert(*id, Type::Sampler)),
            (op::TYPE_ARRAY, [id, of, n]) => drop(p.types.insert(*id, Type::Array { of: *of, n: *n })),
            (op::TYPE_RUNTIME_ARRAY, [id, _]) => drop(p.types.insert(*id, Type::Endless)),
            (op::TYPE_STRUCT, [id, members @ ..]) => drop(p.types.insert(*id, Type::Struct(members))),
            (op::TYPE_POINTER, [id, _, of]) => drop(p.types.insert(*id, Type::Pointer(*of))),
            (op::CONSTANT, [_, id, value, ..]) => drop(p.constants.insert(*id, *value)),
            (op::VARIABLE, [ty, id, class, ..]) => p.variables.push((*ty, *id, *class)),
            (op::DECORATE, [_, deco::SPEC_ID, number]) => out.constants.push(*number),
            (op::DECORATE, [id, d, more @ ..]) => {
                p.decorations.insert((*id, *d), first(more));
            }
            (op::MEMBER_DECORATE, [id, member, d, more @ ..]) => {
                p.members.insert((*id, *member, *d), first(more));
            }
            _ => {}
        }
    }
    for &(ty, id, class) in &p.variables {
        if class == storage::OUTPUT {
            if let Some(l) = p.decorations.get(&(id, deco::LOCATION)).filter(|l| **l < 32) {
                out.outputs |= 1 << l
            }
        } else if let Some(r) = p.resource(ty, id, class)? {
            out.resources.push(r)
        }
    }
    out.resources.sort_by_key(|r| (r.set, r.binding));
    out.constants.sort_unstable();
    out.constants.dedup();
    if out.entries.is_empty() {
        return Err("SPIR-V without an entry point".into());
    }
    Ok(out)
}

fn stage(model: u32) -> Stage {
    match model {
        0 => Stage::Vertex,
        4 => Stage::Fragment,
        5 => Stage::Compute,
        n => Stage::Other(n),
    }
}

impl Parsed<'_> {
    fn ty(&self, id: u32) -> Result<Type<'_>, String> {
        self.types.get(&id).copied().ok_or_else(|| format!("SPIR-V: type {id} is not declared"))
    }

    /// `None`: not a resource (inputs, workgroup memory, private variables).
    fn resource(&self, pointer: u32, id: u32, class: u32) -> Result<Option<Resource>, String> {
        if ![storage::UNIFORM_CONSTANT, storage::UNIFORM, storage::STORAGE_BUFFER].contains(&class) {
            return Ok(None);
        }
        let Type::Pointer(mut of) = self.ty(pointer)? else {
            return Err(format!("SPIR-V: variable {id} is not a pointer"));
        };
        let mut count = 1;
        if let Type::Array { of: element, n } = self.ty(of)? {
            count = self.constants.get(&n).copied().ok_or("SPIR-V: array of resources without a fixed length")?;
            of = element
        }
        let old_storage = self.decorations.contains_key(&(of, deco::BUFFER_BLOCK));
        let kind = match (class, self.ty(of)?) {
            (storage::STORAGE_BUFFER, _) => Kind::Storage,
            (storage::UNIFORM, _) if old_storage => Kind::Storage,
            (storage::UNIFORM, _) => Kind::Uniform,
            (_, Type::Sampler) => Kind::Sampler,
            (_, Type::Image { dim: DIM_SUBPASS, .. }) => Kind::Tile,
            (_, Type::Image { sampled: 2, .. }) => Kind::StorageImage,
            (_, Type::Image { .. }) => Kind::Sampled,
            _ => return Err(format!("SPIR-V: variable {id} is a resource of a sort we do not use")),
        };
        let number = |d| self.decorations.get(&(id, d)).copied();
        let binding = number(deco::BINDING).ok_or_else(|| format!("SPIR-V: resource {id} has no binding"))?;
        let size = if kind == Kind::Uniform { self.size(of, 0)? } else { 0 };
        let view = match self.ty(of)? {
            Type::Image { dim: DIM_2D, depth, arrayed, .. } => Some(match (depth == 1, arrayed == 1) {
                (false, false) => View::Flat,
                (false, true) => View::Array,
                (true, false) => View::Shadow,
                (true, true) => View::ShadowArray,
            }),
            Type::Image { dim: DIM_3D, .. } => Some(View::Volume),
            _ => None,
        };
        let (set, attachment) = (number(deco::SET).unwrap_or(0), number(deco::INPUT_ATTACHMENT));
        Ok(Some(Resource { set, binding, kind, count, size, attachment, view }))
    }

    /// Bytes a value takes in a block. Endless arrays count as nothing.
    fn size(&self, id: u32, depth: u32) -> Result<u32, String> {
        if depth > MAX_DEPTH {
            return Err("SPIR-V: types nested too deeply".into());
        }
        let stride = |of: u32, id: u32| {
            let known = self.decorations.get(&(id, deco::ARRAY_STRIDE)).copied();
            known.map_or_else(|| self.size(of, depth + 1), Ok)
        };
        Ok(match self.ty(id)? {
            Type::Scalar(bytes) => bytes,
            Type::Vector { of, n } => self.size(of, depth + 1)?.saturating_mul(n),
            Type::Matrix { column, n } => self.size(column, depth + 1)?.saturating_mul(n),
            Type::Array { of, n } => {
                let n = self.constants.get(&n).copied().ok_or("SPIR-V: array without a fixed length")?;
                stride(of, id)?.saturating_mul(n)
            }
            Type::Struct(members) => {
                let mut end = 0;
                for (i, m) in members.iter().enumerate() {
                    let at = |d| self.members.get(&(id, i as u32, d)).copied();
                    let bytes = match (self.ty(*m)?, at(deco::MATRIX_STRIDE)) {
                        (Type::Matrix { n, .. }, Some(stride)) => stride.saturating_mul(n),
                        _ => self.size(*m, depth + 1)?,
                    };
                    end = end.max(at(deco::OFFSET).unwrap_or(end).saturating_add(bytes))
                }
                end
            }
            Type::Image { .. } | Type::Sampler | Type::Endless | Type::Pointer(_) => 0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::shaders::table::SPIRV;

    fn read(name: &str) -> Option<Reflection> {
        let (_, bytes) = SPIRV.iter().find(|s| s.0 == name)?;
        Some(reflect(&words(bytes).unwrap()).unwrap_or_else(|e| panic!("{name}: {e}")))
    }

    /// Every shader in the program keeps to the numbers of common.slang.
    #[test]
    fn all_shaders_keep_to_the_binding_plan() {
        assert!(!SPIRV.is_empty());
        for (name, _) in SPIRV {
            let r = read(name).unwrap();
            let [(stage, _)] = r.entries[..] else { panic!("{name}: {} entry points", r.entries.len()) };
            let fragment = stage == Stage::Fragment;
            assert_eq!(fragment, name.ends_with("_fs"), "{name}");
            for x in &r.resources {
                assert_eq!((x.set, x.count), (fragment as u32, 1), "{name}: {x:?}");
                let range = match x.kind {
                    Kind::Uniform | Kind::Storage => 0..16,
                    Kind::Sampled | Kind::StorageImage => 16..40,
                    Kind::Sampler => 40..46,
                    Kind::Tile => 48..56,
                };
                assert!(range.contains(&x.binding), "{name}: {x:?}");
                assert_eq!(x.size > 0, x.kind == Kind::Uniform, "{name}: {x:?}");
                assert_eq!(x.attachment, (x.kind == Kind::Tile).then(|| x.binding - 48), "{name}: {x:?}");
            }
        }
    }

    /// The frame block has the size of the Rust struct it mirrors.
    #[test]
    fn frame_block_matches_rust() {
        let r = read("mesh_vs").unwrap();
        let frame = r.resources.iter().find(|x| x.binding == 0).unwrap();
        assert_eq!((frame.kind, frame.size as usize), (Kind::Uniform, std::mem::size_of::<crate::frame::FrameU>()));
        assert_eq!(read("mesh_fs").unwrap().outputs, 0b11_1111);
        let light = read("light_fs").unwrap();
        assert!(light.outputs & 1 == 1 && light.resources.iter().any(|x| x.kind == Kind::Tile));
    }

    /// `choose_features` in device/start.rs switches on what these need; a new number here needs a new feature there.
    #[test]
    fn shaders_ask_for_nothing_new() {
        // Shader, Float16, Int16, InputAttachment, StorageImageExtendedFormats, ImageQuery, StorageBuffer16BitAccess,
        // UniformAndStorageBuffer16BitAccess, DemoteToHelperInvocation
        let known = [1, 9, 22, 40, 49, 50, 4433, 4434, 5379];
        for (name, _) in SPIRV {
            let new: Vec<u32> = read(name).unwrap().capabilities.into_iter().filter(|c| !known.contains(c)).collect();
            assert!(new.is_empty(), "{name}: capabilities {new:?}");
        }
    }

    /// Cut off or scrambled files give an error or nonsense, but no panic.
    #[test]
    fn broken_files_do_not_panic() {
        assert!(words(&[1, 2, 3]).is_err() && words(&[0; 64]).is_err() && reflect(&[]).is_err() && reflect(&[MAGIC]).is_err());
        let w = words(SPIRV.iter().find(|s| s.0 == "mesh_vs").unwrap().1).unwrap();
        for cut in 1..w.len().min(1500) {
            let _ = reflect(&w[..cut]);
        }
        for at in HEADER..w.len().min(1500) {
            for v in [0, 1, u32::MAX, 0x0001_0000] {
                let mut b = w.clone();
                b[at] = v;
                let _ = reflect(&b);
            }
        }
    }
}
