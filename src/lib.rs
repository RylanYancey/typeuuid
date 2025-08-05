use std::collections::*;
use std::marker::PhantomData;

pub use typeuuid_derive::TypeUuid;

#[cfg(feature = "bevy")]
use bevy::prelude::*;

#[inline(never)]
pub fn __mix_generics(ids: &[u128]) -> u128 {
    let mut hasher = xxhash_rust::xxh3::Xxh3::with_seed(0x9E3779B97F4A7C15);
    for id in ids { hasher.update(&id.to_le_bytes()); }
    hasher.digest128()
}

pub trait TypeUuid {
    fn type_uuid() -> u128;
}

macro_rules! impl_type_uuid {
    ($ident:ty, $uuid:literal) => {
        impl TypeUuid for $ident {
            fn type_uuid() -> u128 {
                $uuid
            }
        }
    };
    (generic; $ident:ident<$($generic:ident),*>, $uuid:literal) => {
        impl<$($generic),*> TypeUuid for $ident<$($generic),*>
        where
            $($generic: TypeUuid,)*
        {
            fn type_uuid() -> u128 {
                __mix_generics(&[$uuid, $(<$generic as TypeUuid>::type_uuid(),)*])
            }
        }
    };
    (tuple; $($generic:ident),*, $uuid:literal) => {
        impl<$($generic),*> TypeUuid for ($($generic),*,)
        where
            $($generic:TypeUuid,)*
        {
            fn type_uuid() -> u128 {
                __mix_generics(&[$uuid, $(<$generic as TypeUuid>::type_uuid(),)*])
            }
        }
    }
}

impl_type_uuid!(String, 0xcbcb4946212ecaf327f49ea6a42beb43);
impl_type_uuid!(u8, 0x75c1b1ffacf7e575cca0591929181ffc);
impl_type_uuid!(u16, 0x3fa47ba1748423552adcebdf5fa77745);
impl_type_uuid!(u32, 0xa36a7e6da75bd0c7dd579bc362c4d0c7);
impl_type_uuid!(u64, 0x8c6a85be21086c9a071fee7a7de2f278);
impl_type_uuid!(u128, 0x9200c17c06b35d2fd9a0c4178906a28e);
impl_type_uuid!(i8, 0xcab12d87f91eb4c480c9b7988ed3b52a);
impl_type_uuid!(i16, 0xb316c776db522c65943399da01be791a);
impl_type_uuid!(i32, 0x589f9066370141c5988837079a9e32f7);
impl_type_uuid!(i64, 0x021a878f1448d93fd599e223c1a8f579);
impl_type_uuid!(i128, 0xe72f634669ca5704db39ccb83956960e);
impl_type_uuid!(bool, 0xdfdc0b29d66d74d17e57635bae16214f);
impl_type_uuid!(char, 0xdbef856f405ab3a9fa39d46726e4c983);
impl_type_uuid!(f32, 0x619e0931e4bb9b9df5e177af79d75716);
impl_type_uuid!(f64, 0xa1993c05c4aaeac0b09d79481d502a6e);
impl_type_uuid!(usize, 0xd12642a00be4bf035cfb3ef953eac57a);
impl_type_uuid!(isize, 0x99556ea48dcb089d7dece5a42749d2a8);
impl_type_uuid!(() ,0xb9043729a2b160931f8867ac15a2d3a4);
impl_type_uuid!(std::net::Ipv4Addr, 0x4a8485c36624583deb027462269536b9);
impl_type_uuid!(std::net::SocketAddr, 0x42f089abaa5ff5794dc29c1506f445d3);
impl_type_uuid!(std::path::PathBuf, 0x6a99385b420320f3a697e24a0d26576e);
impl_type_uuid!(std::net::Ipv6Addr, 0xd51b65fcee688434a6b807b05207d2e9);
impl_type_uuid!(std::cmp::Ordering, 0x2352a245b720fe90709f1b4b1adcaa4f);
#[cfg(feature = "bevy")]
impl_type_uuid!(Transform, 0xec4df8cb69317de8eba07e35e5e334eb);
#[cfg(feature = "bevy")]
impl_type_uuid!(Vec2, 0x43cf180e2b25d5b35982f28d900eee09);
#[cfg(feature = "bevy")]
impl_type_uuid!(Vec3, 0x0aab7a01c32b6ed59a6b1b552edc1c98);
#[cfg(feature = "bevy")]
impl_type_uuid!(Vec4, 0x45f67a26ad3a9cbfe15c7140d3b89511);
#[cfg(feature = "bevy")]
impl_type_uuid!(IVec2, 0xd2972c19998b53de9e64745657e2c19a);
#[cfg(feature = "bevy")]
impl_type_uuid!(IVec3, 0xaa669bfee8c3b15fffe7d12207e2b82b);
#[cfg(feature = "bevy")]
impl_type_uuid!(IVec4, 0x79e36fd7ef042452eda4a57e1f88ddb1);
#[cfg(feature = "bevy")]
impl_type_uuid!(UVec2, 0x7d2bf2769bd5e7977545c22c37a94e66);
#[cfg(feature = "bevy")]
impl_type_uuid!(UVec3, 0x7f8720890e22644635734c9a964f158c);
#[cfg(feature = "bevy")]
impl_type_uuid!(UVec4, 0x0cc9dd4b878c215db10c2827da3dc84c);
#[cfg(feature = "bevy")]
impl_type_uuid!(Entity, 0xdb79c5cc0790b0573773281c948495a4);
#[cfg(feature = "bevy")]
impl_type_uuid!(Name, 0xbeaf4cf9e2ca0eb28c0bd48147fe730b);
#[cfg(feature = "bevy")]
impl_type_uuid!(GlobalTransform, 0xb9852ee480591140417597da803125d9);
#[cfg(feature = "bevy")]
impl_type_uuid!(Color, 0x18d61bd26e02d1c7d89810da3809fb71);
#[cfg(feature = "bevy")]
impl_type_uuid!(Image, 0xeee42da541fc3a61e6fd72322aaaeb05);
#[cfg(feature = "bevy")]
impl_type_uuid!(Mesh, 0xe1a521292819396b41b159fe2ef8f992);
#[cfg(feature = "bevy")]
impl_type_uuid!(Mesh2d, 0x76ef5af617a03eb9c68c94a78504f454);
#[cfg(feature = "bevy")]
impl_type_uuid!(Mesh3d, 0x660d749b7d8ac1f89d473d1527d59f1c);
#[cfg(feature = "bevy")]
impl_type_uuid!(StandardMaterial, 0xc0c5329b281c81ded5bff910128663a5);
#[cfg(feature = "bevy")]
impl_type_uuid!(AlphaMode, 0xfbfe8410d3cdada05de6e06688a26d8a);
#[cfg(feature = "bevy")]
impl_type_uuid!(Time, 0xb98b37bb19388866ea883ce1c9fbf2c3);
#[cfg(feature = "bevy")]
impl_type_uuid!(Timer, 0x43413b535734c0f282bce0db5c6454de);
#[cfg(feature = "bevy")]
impl_type_uuid!(KeyCode, 0xa63aa9bdf9ae3613c86f9f10a570a538);
#[cfg(feature = "bevy")]
impl_type_uuid!(MouseButton, 0xe7a46f97e00ca09edf5ac87c80050b56);
#[cfg(feature = "bevy")]
impl_type_uuid!(GamepadButton, 0x9bc80532579ae6dd42a1ba37ac0694ec);
#[cfg(feature = "bevy")]
impl_type_uuid!(Interaction, 0xdd15614d051a688e6852691b1782b477);
impl_type_uuid!(generic; Vec<T>, 0xc1fb15449b31d5bc93f7340d44baabae);
impl_type_uuid!(generic; Option<T>, 0x83cad42007af2e89bd1bf5c135731d36);
impl_type_uuid!(generic; VecDeque<T>, 0xbcbdafb1a42bf95fd29b900e8e4beddc);
impl_type_uuid!(generic; Box<T>, 0xce151f0b1cce292cebe3fb1827854473);
impl_type_uuid!(generic; HashMap<K, V>, 0xdb92c41991d1634266a58939978f0bba);
impl_type_uuid!(generic; HashSet<T>, 0x78882b75e2c0dc64016398144826021b);
impl_type_uuid!(generic; BTreeMap<K, V>, 0x3b3978a2e980a9004e18da001098cccb);
impl_type_uuid!(generic; BTreeSet<K>, 0x14c89750e265274de3f00cc63ff60fb5);
impl_type_uuid!(generic; Result<T, E>, 0x9e49f2b2d64d62959d49a55e4f041d6c);
impl_type_uuid!(generic; PhantomData<T>, 0xbcc4b96a12ca92d7e78e1145093af2da);

impl_type_uuid!(tuple; T1, T2, T3, T4, T5, T6, T7, T8, 0x44b0cd2c38b4c73cd93726766c9b7335);
impl_type_uuid!(tuple; T1, T2, T3, T4, T5, T6, T7, 0xb5f5918758d290a34418c520ff3df03f);
impl_type_uuid!(tuple; T1, T2, T3, T4, T5, T6, 0x85419a8ea708cacd2bf5a38cb4c8ece3);
impl_type_uuid!(tuple; T1, T2, T3, T4, T5, 0x445663bd6607dd2641c103177ddaa330);
impl_type_uuid!(tuple; T1, T2, T3, T4, 0x3a1cd0381b1d4dbacb79ef5a85b80163);
impl_type_uuid!(tuple; T1, T2, T3, 0x9f3793168419e96d4c337bbc09ae9e2a);
impl_type_uuid!(tuple; T1, T2, 0x966d20f1bfc2aec1b9f02b4263612e18);
impl_type_uuid!(tuple; T1, 0x7ff914c8b22cb12df4c8239b827ff391);
