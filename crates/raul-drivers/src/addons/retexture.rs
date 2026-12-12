// SPDX-License-Identifier: GPL-3.0-only
//! Point a mesh (NIF 20.2.0.7, the version of Fallout 3 and New Vegas) at other texture files, every other byte as it
//! was. The texture paths of a mesh are in three places: a `BSShaderTextureSet` (the slots of a lit shader: diffuse,
//! normal map, glow, parallax, environment, environment mask), the file name of a `BSShaderNoLightingProperty`, and the
//! file name of an external `NiSourceTexture` (an index into the header's string table). [`retexture`] hands each of
//! them, as one set of slots, to a function that says what the set becomes; the blocks it changes are written again
//! and the header's block sizes (and string table) follow. Nothing else of the file is decoded.
//!
//! Layouts from `Core/wbDataFormatNif.pas` in TES5Edit/TES5Edit at revision `3ccc9e7d733becfcc97940cf0c877fa3d6213c5b`
//! (MPL-2.0), as lodwright-nif reads the header.

const MAGIC: &[u8] = b"Gamebryo File Format, Version 20.2.0.7";
const VERSION: u32 = 0x1402_0007;

/// Where a set of texture slots sits in the mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetKind {
    /// The slots of a `BSShaderTextureSet`.
    TextureSet,
    /// The one file name of a `BSShaderNoLightingProperty`.
    NoLighting,
    /// The one file name of an external `NiSourceTexture`.
    SourceTexture,
}

/// What [`retexture`] did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Retextured {
    /// The new file; `None` when no set changed.
    pub bytes: Option<Vec<u8>>,
    /// Sets the function changed.
    pub changed: usize,
    /// Sets seen.
    pub sets: usize,
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self
            .at
            .checked_add(n)
            .filter(|e| *e <= self.b.len())
            .ok_or("the mesh ends early")?;
        let s = &self.b[self.at..end];
        self.at = end;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().expect("2")))
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().expect("4")))
    }
    fn short_string(&mut self) -> Result<(), String> {
        let n = self.u8()?;
        self.take(usize::from(n)).map(|_| ())
    }
    fn sized(&mut self) -> Result<&'a [u8], String> {
        let n = self.u32()? as usize;
        self.take(n)
    }
    /// A count of items that each take at least `each` bytes: never more than the bytes left allow.
    fn count(&mut self, each: usize) -> Result<usize, String> {
        let n = self.u32()? as usize;
        if n.saturating_mul(each) > self.b.len() - self.at {
            return Err("a count in the mesh is larger than the file".into());
        }
        Ok(n)
    }
}

fn text(bytes: &[u8]) -> String {
    bytes.iter().map(|b| char::from(*b)).collect()
}

fn bytes_of(text: &str) -> Result<Vec<u8>, String> {
    text.chars()
        .map(|c| u8::try_from(u32::from(c)).map_err(|_| format!("texture path {text:?} is not one byte per letter")))
        .collect()
}

fn put_sized(out: &mut Vec<u8>, s: &[u8]) -> Result<(), String> {
    let n = u32::try_from(s.len()).map_err(|_| "a string is too long")?;
    out.extend_from_slice(&n.to_le_bytes());
    out.extend_from_slice(s);
    Ok(())
}

/// The byte offset of the sized file name in a `BSShaderNoLightingProperty` body, after its `NiObjectNET` and shader
/// fields (texture clamp mode only up to user version 2 of 34).
fn no_lighting_name_at(body: &[u8], uv2: u32) -> Result<usize, String> {
    let mut r = Reader { b: body, at: 0 };
    r.take(4)?; // name
    let extra = r.count(4)?;
    r.take(4 * extra)?; // extra data refs
    r.take(4)?; // controller
    r.take(2 + 4 + 4 + 4 + 4)?; // flags, shader type, shader flags 1 and 2, environment map scale
    if uv2 <= 34 {
        r.take(4)?; // texture clamp mode
    }
    Ok(r.at)
}

/// The string index of an external `NiSourceTexture`'s file name, and its offset in the body; `None` when the texture
/// is inside the file.
fn source_texture_index(body: &[u8]) -> Result<Option<(usize, i32)>, String> {
    let mut r = Reader { b: body, at: 0 };
    r.take(4)?;
    let extra = r.count(4)?;
    r.take(4 * extra)?;
    r.take(4)?;
    if r.u8()? == 0 {
        return Ok(None);
    }
    let at = r.at;
    let index = i32::from_le_bytes(r.take(4)?.try_into().expect("4"));
    Ok(Some((at, index)))
}

/// Read `mesh`, hand each set of texture slots to `remap` (the slots as stored, empty strings included), and write
/// the sets it returns `Some` for. A returned set must have as many slots as it was given.
///
/// # Errors
///
/// The file is not a 20.2.0.7 little-endian NIF, ends early, or `remap` returned a set of another length or a path
/// that is not one byte per letter.
pub fn retexture(
    mesh: &[u8],
    remap: &mut dyn FnMut(SetKind, &[String]) -> Option<Vec<String>>,
) -> Result<Retextured, String> {
    let mut r = Reader { b: mesh, at: 0 };
    let line = mesh
        .iter()
        .take(81)
        .position(|b| *b == 0x0A)
        .ok_or("not a NIF file")?;
    if r.take(line)? != MAGIC {
        return Err("not a NIF 20.2.0.7 file".into());
    }
    r.take(1)?;
    if r.u32()? != VERSION || r.u8()? != 1 {
        return Err("not a NIF 20.2.0.7 little-endian file".into());
    }
    let user_version = r.u32()?;
    let blocks = r.count(6)?;
    let mut uv2 = 0;
    if user_version >= 3 {
        uv2 = r.u32()?;
        r.short_string()?;
        if uv2 > 130 {
            r.u32()?;
        }
        if uv2 < 131 {
            r.short_string()?;
        }
        r.short_string()?;
        if uv2 >= 103 {
            r.short_string()?;
        }
    }
    let types = usize::from(r.u16()?);
    let names = (0..types)
        .map(|_| r.sized())
        .collect::<Result<Vec<_>, _>>()?;
    let mut kinds = Vec::with_capacity(blocks);
    for _ in 0..blocks {
        let i = usize::from(r.u16()? & 0x7FFF);
        kinds.push(*names.get(i).ok_or("a block type index is out of range")?);
    }
    let sizes_at = r.at;
    let mut sizes = Vec::with_capacity(blocks);
    for _ in 0..blocks {
        sizes.push(r.u32()? as usize);
    }
    let strings_at = r.at;
    let n_strings = r.count(4)?;
    r.u32()?; // longest string
    let mut strings = (0..n_strings)
        .map(|_| r.sized().map(<[u8]>::to_vec))
        .collect::<Result<Vec<_>, _>>()?;
    let groups = r.count(4)?;
    r.take(4 * groups)?;
    let groups_at = r.at - 4 - 4 * groups;
    let mut bodies: Vec<std::borrow::Cow<'_, [u8]>> = Vec::with_capacity(blocks);
    for size in &sizes {
        bodies.push(std::borrow::Cow::Borrowed(r.take(*size)?));
    }
    let footer = &mesh[r.at..];

    let mut out = Retextured::default();
    let mut strings_changed = false;
    let mut fit = |kind: SetKind, slots: Vec<String>, out: &mut Retextured| -> Result<Option<Vec<String>>, String> {
        out.sets += 1;
        let Some(new) = remap(kind, &slots) else {
            return Ok(None);
        };
        if new.len() != slots.len() {
            return Err("a remapped texture set has another number of slots".into());
        }
        if new == slots {
            return Ok(None);
        }
        out.changed += 1;
        Ok(Some(new))
    };
    for (i, kind) in kinds.iter().enumerate() {
        match *kind {
            b"BSShaderTextureSet" => {
                let mut br = Reader { b: &bodies[i], at: 0 };
                let n = br.count(4)?;
                let slots = (0..n)
                    .map(|_| br.sized().map(text))
                    .collect::<Result<Vec<_>, _>>()?;
                let rest = &bodies[i][br.at..];
                if let Some(new) = fit(SetKind::TextureSet, slots, &mut out)? {
                    let mut body = Vec::with_capacity(bodies[i].len() + 64);
                    body.extend_from_slice(&u32::try_from(new.len()).map_err(|_| "too many slots")?.to_le_bytes());
                    for s in &new {
                        put_sized(&mut body, &bytes_of(s)?)?;
                    }
                    body.extend_from_slice(rest);
                    bodies[i] = std::borrow::Cow::Owned(body);
                }
            }
            b"BSShaderNoLightingProperty" => {
                let at = no_lighting_name_at(&bodies[i], uv2)?;
                let mut br = Reader { b: &bodies[i], at };
                let name = text(br.sized()?);
                let end = br.at;
                if let Some(new) = fit(SetKind::NoLighting, vec![name], &mut out)? {
                    let mut body = bodies[i][..at].to_vec();
                    put_sized(&mut body, &bytes_of(&new[0])?)?;
                    body.extend_from_slice(&bodies[i][end..]);
                    bodies[i] = std::borrow::Cow::Owned(body);
                }
            }
            b"NiSourceTexture" => {
                let Some((at, index)) = source_texture_index(&bodies[i])? else {
                    continue;
                };
                let Some(old) = usize::try_from(index).ok().and_then(|x| strings.get(x)) else {
                    continue;
                };
                if let Some(new) = fit(SetKind::SourceTexture, vec![text(old)], &mut out)? {
                    // A new string of its own, so another use of the old one stays as it was.
                    let new_index = i32::try_from(strings.len()).map_err(|_| "too many strings")?;
                    strings.push(bytes_of(&new[0])?);
                    strings_changed = true;
                    let mut body = bodies[i].to_vec();
                    body[at..at + 4].copy_from_slice(&new_index.to_le_bytes());
                    bodies[i] = std::borrow::Cow::Owned(body);
                }
            }
            _ => {}
        }
    }
    if out.changed == 0 {
        return Ok(out);
    }
    let mut file = Vec::with_capacity(mesh.len() + 1024);
    file.extend_from_slice(&mesh[..sizes_at]);
    for body in &bodies {
        file.extend_from_slice(&u32::try_from(body.len()).map_err(|_| "a block is too large")?.to_le_bytes());
    }
    if strings_changed {
        file.extend_from_slice(&u32::try_from(strings.len()).map_err(|_| "too many strings")?.to_le_bytes());
        let longest = strings.iter().map(Vec::len).max().unwrap_or(0);
        file.extend_from_slice(&u32::try_from(longest).map_err(|_| "a string is too long")?.to_le_bytes());
        for s in &strings {
            put_sized(&mut file, s)?;
        }
        file.extend_from_slice(&mesh[groups_at..groups_at + 4 + 4 * groups]);
    } else {
        file.extend_from_slice(&mesh[strings_at..groups_at + 4 + 4 * groups]);
    }
    for body in &bodies {
        file.extend_from_slice(body);
    }
    file.extend_from_slice(footer);
    out.bytes = Some(file);
    Ok(out)
}

/// A texture path as a key: lower case, `\` separators, without a leading `data\` and `textures\`.
#[must_use]
pub fn texture_key(path: &str) -> String {
    let mut s = path.trim().replace('/', "\\").to_ascii_lowercase();
    while let Some(rest) = s.strip_prefix('\\') {
        s = rest.to_owned();
    }
    for prefix in ["data\\", "textures\\"] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest.to_owned();
        }
    }
    s
}

/// A small mesh for tests: the header of a Bethesda 20.2.0.7 file (user version 11, user version 2 of 34) with the
/// given blocks (type name, body) and strings, one root.
#[cfg(test)]
pub fn synthetic_mesh(blocks: &[(&str, Vec<u8>)], strings: &[&str]) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    out.push(0x0A);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.push(1);
    out.extend_from_slice(&11u32.to_le_bytes());
    out.extend_from_slice(&u32::try_from(blocks.len()).unwrap().to_le_bytes());
    out.extend_from_slice(&34u32.to_le_bytes());
    for s in ["raul", "", ""] {
        out.push(u8::try_from(s.len()).unwrap());
        out.extend_from_slice(s.as_bytes());
    }
    let mut types: Vec<&str> = Vec::new();
    for (t, _) in blocks {
        if !types.contains(t) {
            types.push(t);
        }
    }
    out.extend_from_slice(&u16::try_from(types.len()).unwrap().to_le_bytes());
    for t in &types {
        put_sized(&mut out, t.as_bytes()).unwrap();
    }
    for (t, _) in blocks {
        let i = types.iter().position(|x| x == t).unwrap();
        out.extend_from_slice(&u16::try_from(i).unwrap().to_le_bytes());
    }
    for (_, b) in blocks {
        out.extend_from_slice(&u32::try_from(b.len()).unwrap().to_le_bytes());
    }
    out.extend_from_slice(&u32::try_from(strings.len()).unwrap().to_le_bytes());
    let longest = strings.iter().map(|s| s.len()).max().unwrap_or(0);
    out.extend_from_slice(&u32::try_from(longest).unwrap().to_le_bytes());
    for s in strings {
        put_sized(&mut out, s.as_bytes()).unwrap();
    }
    out.extend_from_slice(&0u32.to_le_bytes());
    for (_, b) in blocks {
        out.extend_from_slice(b);
    }
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texture_set(slots: &[&str]) -> Vec<u8> {
        let mut b = u32::try_from(slots.len()).unwrap().to_le_bytes().to_vec();
        for s in slots {
            put_sized(&mut b, s.as_bytes()).unwrap();
        }
        b
    }

    fn no_lighting(name: &str) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&(-1i32).to_le_bytes()); // name
        b.extend_from_slice(&0u32.to_le_bytes()); // extra data
        b.extend_from_slice(&(-1i32).to_le_bytes()); // controller
        b.extend_from_slice(&[0u8; 18]); // flags .. env map scale
        b.extend_from_slice(&3u32.to_le_bytes()); // clamp mode
        put_sized(&mut b, name.as_bytes()).unwrap();
        b.extend_from_slice(&[1, 2, 3, 4]); // falloff values
        b
    }

    fn source_texture(index: i32) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&(-1i32).to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&(-1i32).to_le_bytes());
        b.push(1); // external
        b.extend_from_slice(&index.to_le_bytes());
        b.extend_from_slice(&[9, 9, 9]);
        b
    }

    fn sample() -> Vec<u8> {
        synthetic_mesh(
            &[
                ("NiNode", vec![7; 12]),
                (
                    "BSShaderTextureSet",
                    texture_set(&[
                        "textures\\architecture\\urban\\hotelwall01.dds",
                        "textures\\architecture\\urban\\hotelwall01_n.dds",
                        "",
                        "",
                        "",
                        "",
                    ]),
                ),
                ("BSShaderNoLightingProperty", no_lighting("textures\\effects\\glow.dds")),
                ("NiSourceTexture", source_texture(1)),
                ("NiNode", vec![8; 5]),
            ],
            &["Scene Root", "textures\\architecture\\urban\\trusswork01.dds"],
        )
    }

    fn sets(mesh: &[u8]) -> Vec<(SetKind, Vec<String>)> {
        let mut seen = Vec::new();
        retexture(mesh, &mut |k, s| {
            seen.push((k, s.to_vec()));
            None
        })
        .unwrap();
        seen
    }

    #[test]
    fn every_set_is_read_and_nothing_changes_when_nothing_is_remapped() {
        let mesh = sample();
        let mut n = 0;
        let done = retexture(&mesh, &mut |_, _| {
            n += 1;
            None
        })
        .unwrap();
        assert_eq!((done.sets, done.changed, n), (3, 0, 3));
        assert!(done.bytes.is_none());
        let seen = sets(&mesh);
        assert_eq!(seen[0].0, SetKind::TextureSet);
        assert_eq!(seen[0].1.len(), 6);
        assert_eq!(seen[1].1, vec!["textures\\effects\\glow.dds".to_owned()]);
        assert_eq!(seen[2].1, vec!["textures\\architecture\\urban\\trusswork01.dds".to_owned()]);
    }

    #[test]
    fn a_remapped_set_is_written_and_the_rest_of_the_file_stays() {
        let mesh = sample();
        let done = retexture(&mesh, &mut |k, s| {
            (k == SetKind::TextureSet).then(|| {
                s.iter()
                    .map(|x| {
                        if x.is_empty() {
                            String::new()
                        } else {
                            format!("textures\\raul\\capital\\{}", texture_key(x))
                        }
                    })
                    .collect()
            })
        })
        .unwrap();
        assert_eq!(done.changed, 1);
        let new = done.bytes.unwrap();
        let seen = sets(&new);
        assert_eq!(
            seen[0].1[..2],
            [
                "textures\\raul\\capital\\architecture\\urban\\hotelwall01.dds".to_owned(),
                "textures\\raul\\capital\\architecture\\urban\\hotelwall01_n.dds".to_owned()
            ]
        );
        assert_eq!(seen[1], sets(&mesh)[1]);
        assert_eq!(seen[2], sets(&mesh)[2]);
        // The blocks after the changed one are byte for byte the same, and so is the footer.
        assert!(new.ends_with(&[&[8u8; 5][..], &1u32.to_le_bytes(), &0i32.to_le_bytes()].concat()));
        assert_eq!(new.len(), mesh.len() + 2 * "raul\\capital\\".len());
    }

    #[test]
    fn a_source_texture_gets_a_string_of_its_own_and_a_no_lighting_name_is_rewritten() {
        let mesh = sample();
        let done = retexture(&mesh, &mut |k, s| match k {
            SetKind::TextureSet => None,
            _ => Some(vec![s[0].replace("textures\\", "textures\\raul\\capital\\")]),
        })
        .unwrap();
        assert_eq!(done.changed, 2);
        let seen = sets(&done.bytes.unwrap());
        assert_eq!(seen[1].1[0], "textures\\raul\\capital\\effects\\glow.dds");
        assert_eq!(seen[2].1[0], "textures\\raul\\capital\\architecture\\urban\\trusswork01.dds");
    }

    #[test]
    fn a_set_of_another_length_and_a_broken_file_are_refused() {
        let mesh = sample();
        assert!(retexture(&mesh, &mut |_, _| Some(vec![])).is_err());
        assert!(retexture(&mesh[..mesh.len() / 2], &mut |_, _| None).is_err());
        assert!(retexture(b"not a mesh at all\n", &mut |_, _| None).is_err());
        let mut huge = mesh.clone();
        // A block count far larger than the file is refused before anything is allocated for it.
        let at = MAGIC.len() + 1 + 4 + 1 + 4;
        huge[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(retexture(&huge, &mut |_, _| None).is_err());
    }

    #[test]
    fn texture_keys_drop_the_folder_prefixes_and_case() {
        assert_eq!(texture_key("Textures\\Architecture\\A.dds"), "architecture\\a.dds");
        assert_eq!(texture_key("data/textures/x/y.DDS"), "x\\y.dds");
        assert_eq!(texture_key("\\textures\\x.dds"), "x.dds");
    }
}
