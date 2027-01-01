//! Minimal effect graph nodes for `CompositionEffectFactory`: the compositor only needs to be
//! told which Direct2D effect it is and what its properties are.
use windows::core::*;
use windows::Foundation::{IPropertyValue, PropertyValue};
use windows::Graphics::Effects::{IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectSource_Impl, IGraphicsEffect_Impl};
use windows::Win32::Foundation::E_INVALIDARG;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_BLEND_MODE, D2D1_BLEND_MODE_LIGHTEN, D2D1_BLEND_MODE_MULTIPLY};
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::System::WinRT::Graphics::Direct2D::*;

pub enum Value {
    Bool(bool),
    F32(f32),
    U32(u32),
}

#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
pub struct Effect {
    id: GUID,
    values: Vec<Value>,
    sources: Vec<IGraphicsEffectSource>,
}

impl Effect {
    pub fn saturation(source: IGraphicsEffectSource, amount: f32) -> IGraphicsEffect {
        Effect { id: CLSID_D2D1Saturation, values: vec![Value::F32(amount)], sources: vec![source] }.into()
    }
    pub fn blur(source: IGraphicsEffectSource, sigma: f32) -> IGraphicsEffect {
        // Deviation, optimisation (balanced), border (hard: no transparent edge creeping in).
        Effect { id: CLSID_D2D1GaussianBlur, values: vec![Value::F32(sigma), Value::U32(1), Value::U32(1)], sources: vec![source] }.into()
    }
    /// Every colour channel becomes `amplitude` times itself to the power of `exponent`, plus `offset`, kept
    /// between 0 and 1. Alpha stays.
    pub fn gamma(source: IGraphicsEffectSource, amplitude: f32, exponent: f32, offset: f32) -> IGraphicsEffect {
        let colour = || [Value::F32(amplitude), Value::F32(exponent), Value::F32(offset), Value::Bool(false)];
        let alpha = [Value::F32(1.0), Value::F32(1.0), Value::F32(0.0), Value::Bool(true)];
        let values = colour().into_iter().chain(colour()).chain(colour()).chain(alpha).chain([Value::Bool(true)]).collect();
        Effect { id: CLSID_D2D1GammaTransfer, values, sources: vec![source] }.into()
    }
    /// Every colour channel kept between 0 and 1, as a picture keeps it. Between two effects a saturated colour has
    /// channels outside of that.
    pub fn clamped(source: IGraphicsEffectSource) -> IGraphicsEffect {
        // The linear transfer that changes nothing, with its output clamped: intercept, slope, disabled.
        let channel = |off: bool| [Value::F32(0.0), Value::F32(1.0), Value::Bool(off)];
        let values = [false, false, false, true].into_iter().flat_map(channel).chain([Value::Bool(true)]).collect();
        Effect { id: CLSID_D2D1LinearTransfer, values, sources: vec![source] }.into()
    }
    /// The two multiplied, channel by channel.
    pub fn multiply(source: IGraphicsEffectSource, by: IGraphicsEffectSource) -> IGraphicsEffect {
        Effect::blend(source, by, D2D1_BLEND_MODE_MULTIPLY)
    }
    /// The lighter of the two in every channel.
    pub fn lighten(source: IGraphicsEffectSource, other: IGraphicsEffectSource) -> IGraphicsEffect {
        Effect::blend(source, other, D2D1_BLEND_MODE_LIGHTEN)
    }
    fn blend(a: IGraphicsEffectSource, b: IGraphicsEffectSource, mode: D2D1_BLEND_MODE) -> IGraphicsEffect {
        Effect { id: CLSID_D2D1Blend, values: vec![Value::U32(mode.0 as u32)], sources: vec![a, b] }.into()
    }
}

impl IGraphicsEffect_Impl for Effect_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok(HSTRING::new())
    }
    fn SetName(&self, _: &HSTRING) -> Result<()> {
        Ok(())
    }
}
impl IGraphicsEffectSource_Impl for Effect_Impl {}
impl IGraphicsEffectD2D1Interop_Impl for Effect_Impl {
    fn GetEffectId(&self) -> Result<GUID> {
        Ok(self.id)
    }
    fn GetNamedPropertyMapping(&self, _: &PCWSTR, _: *mut u32, _: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING) -> Result<()> {
        Err(E_INVALIDARG.into())
    }
    fn GetPropertyCount(&self) -> Result<u32> {
        Ok(self.values.len() as u32)
    }
    fn GetProperty(&self, i: u32) -> Result<IPropertyValue> {
        match self.values.get(i as usize) {
            Some(Value::Bool(v)) => PropertyValue::CreateBoolean(*v)?.cast(),
            Some(Value::F32(v)) => PropertyValue::CreateSingle(*v)?.cast(),
            Some(Value::U32(v)) => PropertyValue::CreateUInt32(*v)?.cast(),
            None => Err(E_INVALIDARG.into()),
        }
    }
    fn GetSource(&self, i: u32) -> Result<IGraphicsEffectSource> {
        self.sources.get(i as usize).cloned().ok_or_else(|| E_INVALIDARG.into())
    }
    fn GetSourceCount(&self) -> Result<u32> {
        Ok(self.sources.len() as u32)
    }
}
