// Cut out of the `windows` crate by tools/slice_windows.py. Do not edit.
// Copyright (c) Microsoft Corporation, MIT or Apache-2.0.
pub mod Foundation {
    windows_core::imp::define_winrt_interface!(IClosable, IClosable_Vtbl, 0x30d5a829_7fa4_4026_83bb_d75bae4ea99e, b"Windows.Foundation.IClosable");
    windows_core::imp::interface_hierarchy!(IClosable, windows_core::IUnknown, windows_core::IInspectable);
    impl IClosable {
        pub fn Close(&self) -> windows_core::Result<()> {
            unsafe { (windows_core::Interface::vtable(self).Close)(windows_core::Interface::as_raw(self)).ok() }
        }
    }
    impl windows_core::RuntimeName for IClosable {
        const NAME: &'static str = "Windows.Foundation.IClosable";
    }
    #[repr(C)]
    #[doc(hidden)]
    pub struct IClosable_Vtbl {
        pub base__: windows_core::IInspectable_Vtbl,
        pub Close: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    }
    #[repr(C)]
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Rect {
        pub X: f32,
        pub Y: f32,
        pub Width: f32,
        pub Height: f32,
    }
    impl windows_core::imp::TypeKind for Rect {
        type TypeKind = windows_core::imp::CopyType;
    }
    impl windows_core::RuntimeType for Rect {
        const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(b"struct(Windows.Foundation.Rect;f4;f4;f4;f4)");
        const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(b"Windows.Foundation.Rect");
    }
}
pub mod Globalization {
    windows_core::imp::define_winrt_interface!(ILanguage, ILanguage_Vtbl, 0xea79a752_f7c2_4265_b1bd_c4dec4e4f080, b"Windows.Globalization.ILanguage");
    windows_core::imp::define_winrt_interface!(ILanguageFactory, ILanguageFactory_Vtbl, 0x9b0252ac_0c27_44f8_b792_9793fb66c63e, b"Windows.Globalization.ILanguageFactory");
    #[repr(C)]
    #[doc(hidden)]
    pub struct ILanguageFactory_Vtbl {
        pub base__: windows_core::IInspectable_Vtbl,
        pub CreateLanguage: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
    }
    #[repr(C)]
    #[doc(hidden)]
    pub struct ILanguage_Vtbl {
        pub base__: windows_core::IInspectable_Vtbl,
        pub LanguageTag: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
        DisplayName: usize,
        NativeName: usize,
        pub Script: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
    }
    #[repr(transparent)]
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct Language(windows_core::IUnknown);
    windows_core::imp::interface_hierarchy!(Language, windows_core::IUnknown, windows_core::IInspectable);
    impl Language {
        pub fn LanguageTag(&self) -> windows_core::Result<windows_core::HSTRING> {
            unsafe {
                let mut result__ = core::mem::zeroed();
                (windows_core::Interface::vtable(self).LanguageTag)(windows_core::Interface::as_raw(self), &mut result__).map(|| core::mem::transmute(result__))
            }
        }
        pub fn Script(&self) -> windows_core::Result<windows_core::HSTRING> {
            unsafe {
                let mut result__ = core::mem::zeroed();
                (windows_core::Interface::vtable(self).Script)(windows_core::Interface::as_raw(self), &mut result__).map(|| core::mem::transmute(result__))
            }
        }
        pub fn CreateLanguage(languagetag: &windows_core::HSTRING) -> windows_core::Result<Self> {
            Self::ILanguageFactory(|this| unsafe {
                let mut result__ = core::mem::zeroed();
                (windows_core::Interface::vtable(this).CreateLanguage)(windows_core::Interface::as_raw(this), core::mem::transmute_copy(languagetag), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
            })
        }
        fn ILanguageFactory<R, F: FnOnce(&ILanguageFactory) -> windows_core::Result<R>>(callback: F) -> windows_core::Result<R> {
            static SHARED: windows_core::imp::FactoryCache<Language, ILanguageFactory> = windows_core::imp::FactoryCache::new();
            SHARED.call(callback)
        }
    }
    impl windows_core::RuntimeType for Language {
        const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<Self, ILanguage>();
    }
    unsafe impl windows_core::Interface for Language {
        type Vtable = <ILanguage as windows_core::Interface>::Vtable;
        const IID: windows_core::GUID = <ILanguage as windows_core::Interface>::IID;
        const INSPECTABLE: bool = true;
    }
    impl windows_core::RuntimeName for Language {
        const NAME: &'static str = "Windows.Globalization.Language";
    }
    unsafe impl Send for Language {}
    unsafe impl Sync for Language {}
}
pub mod Graphics {
    pub mod Imaging {
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct BitmapAlphaMode(pub i32);
        impl BitmapAlphaMode {
            pub const Premultiplied: Self = Self(0);
            pub const Straight: Self = Self(1);
            pub const Ignore: Self = Self(2);
        }
        impl windows_core::imp::TypeKind for BitmapAlphaMode {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for BitmapAlphaMode {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Graphics.Imaging.BitmapAlphaMode;i4)");
            const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(b"Windows.Graphics.Imaging.BitmapAlphaMode");
        }
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct BitmapPixelFormat(pub i32);
        impl BitmapPixelFormat {
            pub const Unknown: Self = Self(0);
            pub const Rgba16: Self = Self(12);
            pub const Rgba8: Self = Self(30);
            pub const Gray16: Self = Self(57);
            pub const Gray8: Self = Self(62);
            pub const Bgra8: Self = Self(87);
            pub const Nv12: Self = Self(103);
            pub const P010: Self = Self(104);
            pub const Yuy2: Self = Self(107);
        }
        impl windows_core::imp::TypeKind for BitmapPixelFormat {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for BitmapPixelFormat {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Graphics.Imaging.BitmapPixelFormat;i4)");
            const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(b"Windows.Graphics.Imaging.BitmapPixelFormat");
        }
        windows_core::imp::define_winrt_interface!(ISoftwareBitmap, ISoftwareBitmap_Vtbl, 0x689e0708_7eef_483f_963f_da938818e073, b"Windows.Graphics.Imaging.ISoftwareBitmap");
        windows_core::imp::define_winrt_interface!(ISoftwareBitmapStatics, ISoftwareBitmapStatics_Vtbl, 0xdf0385db_672f_4a9d_806e_c2442f343e86, b"Windows.Graphics.Imaging.ISoftwareBitmapStatics");
        #[repr(C)]
        #[doc(hidden)]
        pub struct ISoftwareBitmapStatics_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub Copy: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            Convert: usize,
            ConvertWithAlpha: usize,
            pub CreateCopyFromBuffer: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, BitmapPixelFormat, i32, i32, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            CreateCopyWithAlphaFromBuffer: usize,
            CreateCopyFromSurfaceAsync: usize,
            CreateCopyWithAlphaFromSurfaceAsync: usize,
        }
        #[repr(C)]
        #[doc(hidden)]
        pub struct ISoftwareBitmap_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub BitmapPixelFormat: unsafe extern "system" fn(*mut core::ffi::c_void, *mut BitmapPixelFormat) -> windows_core::HRESULT,
            BitmapAlphaMode: usize,
            PixelWidth: usize,
            PixelHeight: usize,
            IsReadOnly: usize,
            SetDpiX: usize,
            DpiX: usize,
            SetDpiY: usize,
            DpiY: usize,
            LockBuffer: usize,
            CopyTo: usize,
            CopyFromBuffer: usize,
            CopyToBuffer: usize,
            GetReadOnlyView: usize,
        }
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct SoftwareBitmap(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(SoftwareBitmap, windows_core::IUnknown, windows_core::IInspectable);
        windows_core::imp::required_hierarchy!(SoftwareBitmap, super::super::Foundation::IClosable);
        impl SoftwareBitmap {
            pub fn Close(&self) -> windows_core::Result<()> {
                let this = &windows_core::Interface::cast::<super::super::Foundation::IClosable>(self)?;
                unsafe { (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this)).ok() }
            }
            pub fn BitmapPixelFormat(&self) -> windows_core::Result<BitmapPixelFormat> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).BitmapPixelFormat)(windows_core::Interface::as_raw(self), &mut result__).map(|| result__)
                }
            }
            pub fn Copy<P0>(source: P0) -> windows_core::Result<Self>
            where
                P0: windows_core::Param<Self>,
            {
                Self::ISoftwareBitmapStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).Copy)(windows_core::Interface::as_raw(this), source.param().abi(), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateCopyFromBuffer<P0>(source: P0, format: BitmapPixelFormat, width: i32, height: i32) -> windows_core::Result<Self>
            where
                P0: windows_core::Param<super::super::Storage::Streams::IBuffer>,
            {
                Self::ISoftwareBitmapStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateCopyFromBuffer)(windows_core::Interface::as_raw(this), source.param().abi(), format, width, height, &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            fn ISoftwareBitmapStatics<R, F: FnOnce(&ISoftwareBitmapStatics) -> windows_core::Result<R>>(callback: F) -> windows_core::Result<R> {
                static SHARED: windows_core::imp::FactoryCache<SoftwareBitmap, ISoftwareBitmapStatics> = windows_core::imp::FactoryCache::new();
                SHARED.call(callback)
            }
        }
        impl windows_core::RuntimeType for SoftwareBitmap {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<Self, ISoftwareBitmap>();
        }
        unsafe impl windows_core::Interface for SoftwareBitmap {
            type Vtable = <ISoftwareBitmap as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <ISoftwareBitmap as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl windows_core::RuntimeName for SoftwareBitmap {
            const NAME: &'static str = "Windows.Graphics.Imaging.SoftwareBitmap";
        }
        unsafe impl Send for SoftwareBitmap {}
        unsafe impl Sync for SoftwareBitmap {}
    }
}
pub mod Media {
    pub mod Core {
        windows_core::imp::define_winrt_interface!(ITimedMetadataTrackProvider, ITimedMetadataTrackProvider_Vtbl, 0x3b7f2024_f74e_4ade_93c5_219da05b6856, b"Windows.Media.Core.ITimedMetadataTrackProvider");
        windows_core::imp::interface_hierarchy!(ITimedMetadataTrackProvider, windows_core::IUnknown, windows_core::IInspectable);
        impl ITimedMetadataTrackProvider {
        }
        impl windows_core::RuntimeName for ITimedMetadataTrackProvider {
            const NAME: &'static str = "Windows.Media.Core.ITimedMetadataTrackProvider";
        }
        #[repr(C)]
        #[doc(hidden)]
        pub struct ITimedMetadataTrackProvider_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            TimedMetadataTracks: usize,
        }
    }
    pub mod Ocr {
        windows_core::imp::define_winrt_interface!(IOcrEngine, IOcrEngine_Vtbl, 0x5a14bc41_5b76_3140_b680_8825562683ac, b"Windows.Media.Ocr.IOcrEngine");
        windows_core::imp::define_winrt_interface!(IOcrEngineStatics, IOcrEngineStatics_Vtbl, 0x5bffa85a_3384_3540_9940_699120d428a8, b"Windows.Media.Ocr.IOcrEngineStatics");
        #[repr(C)]
        #[doc(hidden)]
        pub struct IOcrEngineStatics_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub MaxImageDimension: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
            pub AvailableRecognizerLanguages: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            IsLanguageSupported: usize,
            pub TryCreateFromLanguage: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub TryCreateFromUserProfileLanguages: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
        }
        #[repr(C)]
        #[doc(hidden)]
        pub struct IOcrEngine_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub RecognizeAsync: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            RecognizerLanguage: usize,
        }
        windows_core::imp::define_winrt_interface!(IOcrLine, IOcrLine_Vtbl, 0x0043a16f_e31f_3a24_899c_d444bd088124, b"Windows.Media.Ocr.IOcrLine");
        #[repr(C)]
        #[doc(hidden)]
        pub struct IOcrLine_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub Words: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub Text: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(IOcrResult, IOcrResult_Vtbl, 0x9bd235b2_175b_3d6a_92e2_388c206e2f63, b"Windows.Media.Ocr.IOcrResult");
        #[repr(C)]
        #[doc(hidden)]
        pub struct IOcrResult_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub Lines: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            TextAngle: usize,
            pub Text: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(IOcrWord, IOcrWord_Vtbl, 0x3c2a477a_5cd9_3525_ba2a_23d1e0a68a1d, b"Windows.Media.Ocr.IOcrWord");
        #[repr(C)]
        #[doc(hidden)]
        pub struct IOcrWord_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub BoundingRect: unsafe extern "system" fn(*mut core::ffi::c_void, *mut super::super::Foundation::Rect) -> windows_core::HRESULT,
            pub Text: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
        }
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct OcrEngine(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(OcrEngine, windows_core::IUnknown, windows_core::IInspectable);
        impl OcrEngine {
            pub fn RecognizeAsync<P0>(&self, bitmap: P0) -> windows_core::Result<windows_future::IAsyncOperation<OcrResult>>
            where
                P0: windows_core::Param<super::super::Graphics::Imaging::SoftwareBitmap>,
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).RecognizeAsync)(windows_core::Interface::as_raw(self), bitmap.param().abi(), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn MaxImageDimension() -> windows_core::Result<u32> {
                Self::IOcrEngineStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).MaxImageDimension)(windows_core::Interface::as_raw(this), &mut result__).map(|| result__)
                })
            }
            pub fn AvailableRecognizerLanguages() -> windows_core::Result<windows_collections::IVectorView<super::super::Globalization::Language>> {
                Self::IOcrEngineStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).AvailableRecognizerLanguages)(windows_core::Interface::as_raw(this), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn TryCreateFromLanguage<P0>(language: P0) -> windows_core::Result<Self>
            where
                P0: windows_core::Param<super::super::Globalization::Language>,
            {
                Self::IOcrEngineStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).TryCreateFromLanguage)(windows_core::Interface::as_raw(this), language.param().abi(), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn TryCreateFromUserProfileLanguages() -> windows_core::Result<Self> {
                Self::IOcrEngineStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).TryCreateFromUserProfileLanguages)(windows_core::Interface::as_raw(this), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            fn IOcrEngineStatics<R, F: FnOnce(&IOcrEngineStatics) -> windows_core::Result<R>>(callback: F) -> windows_core::Result<R> {
                static SHARED: windows_core::imp::FactoryCache<OcrEngine, IOcrEngineStatics> = windows_core::imp::FactoryCache::new();
                SHARED.call(callback)
            }
        }
        impl windows_core::RuntimeType for OcrEngine {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<Self, IOcrEngine>();
        }
        unsafe impl windows_core::Interface for OcrEngine {
            type Vtable = <IOcrEngine as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IOcrEngine as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl windows_core::RuntimeName for OcrEngine {
            const NAME: &'static str = "Windows.Media.Ocr.OcrEngine";
        }
        unsafe impl Send for OcrEngine {}
        unsafe impl Sync for OcrEngine {}
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct OcrLine(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(OcrLine, windows_core::IUnknown, windows_core::IInspectable);
        impl OcrLine {
            pub fn Words(&self) -> windows_core::Result<windows_collections::IVectorView<OcrWord>> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).Words)(windows_core::Interface::as_raw(self), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn Text(&self) -> windows_core::Result<windows_core::HSTRING> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).Text)(windows_core::Interface::as_raw(self), &mut result__).map(|| core::mem::transmute(result__))
                }
            }
        }
        impl windows_core::RuntimeType for OcrLine {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<Self, IOcrLine>();
        }
        unsafe impl windows_core::Interface for OcrLine {
            type Vtable = <IOcrLine as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IOcrLine as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl windows_core::RuntimeName for OcrLine {
            const NAME: &'static str = "Windows.Media.Ocr.OcrLine";
        }
        unsafe impl Send for OcrLine {}
        unsafe impl Sync for OcrLine {}
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct OcrResult(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(OcrResult, windows_core::IUnknown, windows_core::IInspectable);
        impl OcrResult {
            pub fn Lines(&self) -> windows_core::Result<windows_collections::IVectorView<OcrLine>> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).Lines)(windows_core::Interface::as_raw(self), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn Text(&self) -> windows_core::Result<windows_core::HSTRING> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).Text)(windows_core::Interface::as_raw(self), &mut result__).map(|| core::mem::transmute(result__))
                }
            }
        }
        impl windows_core::RuntimeType for OcrResult {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<Self, IOcrResult>();
        }
        unsafe impl windows_core::Interface for OcrResult {
            type Vtable = <IOcrResult as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IOcrResult as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl windows_core::RuntimeName for OcrResult {
            const NAME: &'static str = "Windows.Media.Ocr.OcrResult";
        }
        unsafe impl Send for OcrResult {}
        unsafe impl Sync for OcrResult {}
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct OcrWord(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(OcrWord, windows_core::IUnknown, windows_core::IInspectable);
        impl OcrWord {
            pub fn BoundingRect(&self) -> windows_core::Result<super::super::Foundation::Rect> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).BoundingRect)(windows_core::Interface::as_raw(self), &mut result__).map(|| result__)
                }
            }
            pub fn Text(&self) -> windows_core::Result<windows_core::HSTRING> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).Text)(windows_core::Interface::as_raw(self), &mut result__).map(|| core::mem::transmute(result__))
                }
            }
        }
        impl windows_core::RuntimeType for OcrWord {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<Self, IOcrWord>();
        }
        unsafe impl windows_core::Interface for OcrWord {
            type Vtable = <IOcrWord as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IOcrWord as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl windows_core::RuntimeName for OcrWord {
            const NAME: &'static str = "Windows.Media.Ocr.OcrWord";
        }
        unsafe impl Send for OcrWord {}
        unsafe impl Sync for OcrWord {}
    }
    pub mod SpeechSynthesis {
        windows_core::imp::define_winrt_interface!(IInstalledVoicesStatic, IInstalledVoicesStatic_Vtbl, 0x7d526ecc_7533_4c3f_85be_888c2baeebdc, b"Windows.Media.SpeechSynthesis.IInstalledVoicesStatic");
        #[repr(C)]
        #[doc(hidden)]
        pub struct IInstalledVoicesStatic_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub AllVoices: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            DefaultVoice: usize,
        }
        windows_core::imp::define_winrt_interface!(ISpeechSynthesisStream, ISpeechSynthesisStream_Vtbl, 0x83e46e93_244c_4622_ba0b_6229c4d0d65d, b"Windows.Media.SpeechSynthesis.ISpeechSynthesisStream");
        #[repr(C)]
        #[doc(hidden)]
        pub struct ISpeechSynthesisStream_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            Markers: usize,
        }
        windows_core::imp::define_winrt_interface!(ISpeechSynthesizer, ISpeechSynthesizer_Vtbl, 0xce9f7c76_97f4_4ced_ad68_d51c458e45c6, b"Windows.Media.SpeechSynthesis.ISpeechSynthesizer");
        windows_core::imp::define_winrt_interface!(ISpeechSynthesizer2, ISpeechSynthesizer2_Vtbl, 0xa7c5ecb2_4339_4d6a_bbf8_c7a4f1544c2e, b"Windows.Media.SpeechSynthesis.ISpeechSynthesizer2");
        #[repr(C)]
        #[doc(hidden)]
        pub struct ISpeechSynthesizer2_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub Options: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(ISpeechSynthesizerOptions, ISpeechSynthesizerOptions_Vtbl, 0xa0e23871_cc3d_43c9_91b1_ee185324d83d, b"Windows.Media.SpeechSynthesis.ISpeechSynthesizerOptions");
        #[repr(C)]
        #[doc(hidden)]
        pub struct ISpeechSynthesizerOptions_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            IncludeWordBoundaryMetadata: usize,
            SetIncludeWordBoundaryMetadata: usize,
            IncludeSentenceBoundaryMetadata: usize,
            SetIncludeSentenceBoundaryMetadata: usize,
        }
        #[repr(C)]
        #[doc(hidden)]
        pub struct ISpeechSynthesizer_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub SynthesizeTextToStreamAsync: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            SynthesizeSsmlToStreamAsync: usize,
            pub SetVoice: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
            Voice: usize,
        }
        windows_core::imp::define_winrt_interface!(IVoiceInformation, IVoiceInformation_Vtbl, 0xb127d6a4_1291_4604_aa9c_83134083352c, b"Windows.Media.SpeechSynthesis.IVoiceInformation");
        #[repr(C)]
        #[doc(hidden)]
        pub struct IVoiceInformation_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            DisplayName: usize,
            pub Id: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub Language: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            Description: usize,
            Gender: usize,
        }
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct SpeechSynthesisStream(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(SpeechSynthesisStream, windows_core::IUnknown, windows_core::IInspectable);
        windows_core::imp::required_hierarchy!(SpeechSynthesisStream, super::super::Foundation::IClosable, super::super::Storage::Streams::IContentTypeProvider, super::super::Storage::Streams::IInputStream, super::super::Storage::Streams::IOutputStream, super::super::Storage::Streams::IRandomAccessStream, super::super::Storage::Streams::IRandomAccessStreamWithContentType, super::Core::ITimedMetadataTrackProvider);
        impl SpeechSynthesisStream {
            pub fn Close(&self) -> windows_core::Result<()> {
                let this = &windows_core::Interface::cast::<super::super::Foundation::IClosable>(self)?;
                unsafe { (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this)).ok() }
            }
            pub fn Size(&self) -> windows_core::Result<u64> {
                let this = &windows_core::Interface::cast::<super::super::Storage::Streams::IRandomAccessStream>(self)?;
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).Size)(windows_core::Interface::as_raw(this), &mut result__).map(|| result__)
                }
            }
            pub fn GetInputStreamAt(&self, position: u64) -> windows_core::Result<super::super::Storage::Streams::IInputStream> {
                let this = &windows_core::Interface::cast::<super::super::Storage::Streams::IRandomAccessStream>(self)?;
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).GetInputStreamAt)(windows_core::Interface::as_raw(this), position, &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn Position(&self) -> windows_core::Result<u64> {
                let this = &windows_core::Interface::cast::<super::super::Storage::Streams::IRandomAccessStream>(self)?;
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).Position)(windows_core::Interface::as_raw(this), &mut result__).map(|| result__)
                }
            }
            pub fn Seek(&self, position: u64) -> windows_core::Result<()> {
                let this = &windows_core::Interface::cast::<super::super::Storage::Streams::IRandomAccessStream>(self)?;
                unsafe { (windows_core::Interface::vtable(this).Seek)(windows_core::Interface::as_raw(this), position).ok() }
            }
        }
        impl windows_core::RuntimeType for SpeechSynthesisStream {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<Self, ISpeechSynthesisStream>();
        }
        unsafe impl windows_core::Interface for SpeechSynthesisStream {
            type Vtable = <ISpeechSynthesisStream as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <ISpeechSynthesisStream as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl windows_core::RuntimeName for SpeechSynthesisStream {
            const NAME: &'static str = "Windows.Media.SpeechSynthesis.SpeechSynthesisStream";
        }
        unsafe impl Send for SpeechSynthesisStream {}
        unsafe impl Sync for SpeechSynthesisStream {}
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct SpeechSynthesizer(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(SpeechSynthesizer, windows_core::IUnknown, windows_core::IInspectable);
        windows_core::imp::required_hierarchy!(SpeechSynthesizer, super::super::Foundation::IClosable);
        impl SpeechSynthesizer {
            pub fn new() -> windows_core::Result<Self> {
                Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
            }
            fn IActivationFactory<R, F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>>(callback: F) -> windows_core::Result<R> {
                static SHARED: windows_core::imp::FactoryCache<SpeechSynthesizer, windows_core::imp::IGenericFactory> = windows_core::imp::FactoryCache::new();
                SHARED.call(callback)
            }
            pub fn Close(&self) -> windows_core::Result<()> {
                let this = &windows_core::Interface::cast::<super::super::Foundation::IClosable>(self)?;
                unsafe { (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this)).ok() }
            }
            pub fn AllVoices() -> windows_core::Result<windows_collections::IVectorView<VoiceInformation>> {
                Self::IInstalledVoicesStatic(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).AllVoices)(windows_core::Interface::as_raw(this), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn SynthesizeTextToStreamAsync(&self, text: &windows_core::HSTRING) -> windows_core::Result<windows_future::IAsyncOperation<SpeechSynthesisStream>> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).SynthesizeTextToStreamAsync)(windows_core::Interface::as_raw(self), core::mem::transmute_copy(text), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn SetVoice<P0>(&self, value: P0) -> windows_core::Result<()>
            where
                P0: windows_core::Param<VoiceInformation>,
            {
                unsafe { (windows_core::Interface::vtable(self).SetVoice)(windows_core::Interface::as_raw(self), value.param().abi()).ok() }
            }
            pub fn Options(&self) -> windows_core::Result<SpeechSynthesizerOptions> {
                let this = &windows_core::Interface::cast::<ISpeechSynthesizer2>(self)?;
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).Options)(windows_core::Interface::as_raw(this), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            fn IInstalledVoicesStatic<R, F: FnOnce(&IInstalledVoicesStatic) -> windows_core::Result<R>>(callback: F) -> windows_core::Result<R> {
                static SHARED: windows_core::imp::FactoryCache<SpeechSynthesizer, IInstalledVoicesStatic> = windows_core::imp::FactoryCache::new();
                SHARED.call(callback)
            }
        }
        impl windows_core::RuntimeType for SpeechSynthesizer {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<Self, ISpeechSynthesizer>();
        }
        unsafe impl windows_core::Interface for SpeechSynthesizer {
            type Vtable = <ISpeechSynthesizer as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <ISpeechSynthesizer as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl windows_core::RuntimeName for SpeechSynthesizer {
            const NAME: &'static str = "Windows.Media.SpeechSynthesis.SpeechSynthesizer";
        }
        unsafe impl Send for SpeechSynthesizer {}
        unsafe impl Sync for SpeechSynthesizer {}
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct SpeechSynthesizerOptions(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(SpeechSynthesizerOptions, windows_core::IUnknown, windows_core::IInspectable);
        impl SpeechSynthesizerOptions {
        }
        impl windows_core::RuntimeType for SpeechSynthesizerOptions {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<Self, ISpeechSynthesizerOptions>();
        }
        unsafe impl windows_core::Interface for SpeechSynthesizerOptions {
            type Vtable = <ISpeechSynthesizerOptions as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <ISpeechSynthesizerOptions as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl windows_core::RuntimeName for SpeechSynthesizerOptions {
            const NAME: &'static str = "Windows.Media.SpeechSynthesis.SpeechSynthesizerOptions";
        }
        unsafe impl Send for SpeechSynthesizerOptions {}
        unsafe impl Sync for SpeechSynthesizerOptions {}
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct VoiceInformation(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(VoiceInformation, windows_core::IUnknown, windows_core::IInspectable);
        impl VoiceInformation {
            pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).Id)(windows_core::Interface::as_raw(self), &mut result__).map(|| core::mem::transmute(result__))
                }
            }
            pub fn Language(&self) -> windows_core::Result<windows_core::HSTRING> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).Language)(windows_core::Interface::as_raw(self), &mut result__).map(|| core::mem::transmute(result__))
                }
            }
        }
        impl windows_core::RuntimeType for VoiceInformation {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<Self, IVoiceInformation>();
        }
        unsafe impl windows_core::Interface for VoiceInformation {
            type Vtable = <IVoiceInformation as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IVoiceInformation as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl windows_core::RuntimeName for VoiceInformation {
            const NAME: &'static str = "Windows.Media.SpeechSynthesis.VoiceInformation";
        }
        unsafe impl Send for VoiceInformation {}
        unsafe impl Sync for VoiceInformation {}
    }
}
pub mod Storage {
    pub mod Streams {
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct ByteOrder(pub i32);
        impl ByteOrder {
            pub const LittleEndian: Self = Self(0);
            pub const BigEndian: Self = Self(1);
        }
        impl windows_core::imp::TypeKind for ByteOrder {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for ByteOrder {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.Streams.ByteOrder;i4)");
            const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.Streams.ByteOrder");
        }
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct DataReader(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(DataReader, windows_core::IUnknown, windows_core::IInspectable, IDataReader);
        windows_core::imp::required_hierarchy!(DataReader, super::super::Foundation::IClosable);
        impl DataReader {
            pub fn Close(&self) -> windows_core::Result<()> {
                let this = &windows_core::Interface::cast::<super::super::Foundation::IClosable>(self)?;
                unsafe { (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this)).ok() }
            }
            pub fn ReadBytes(&self, value: &mut [u8]) -> windows_core::Result<()> {
                unsafe { (windows_core::Interface::vtable(self).ReadBytes)(windows_core::Interface::as_raw(self), value.len().try_into().unwrap(), value.as_mut_ptr()).ok() }
            }
            pub fn LoadAsync(&self, count: u32) -> windows_core::Result<DataReaderLoadOperation> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).LoadAsync)(windows_core::Interface::as_raw(self), count, &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn DetachBuffer(&self) -> windows_core::Result<IBuffer> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).DetachBuffer)(windows_core::Interface::as_raw(self), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn CreateDataReader<P0>(inputstream: P0) -> windows_core::Result<Self>
            where
                P0: windows_core::Param<IInputStream>,
            {
                Self::IDataReaderFactory(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateDataReader)(windows_core::Interface::as_raw(this), inputstream.param().abi(), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            fn IDataReaderFactory<R, F: FnOnce(&IDataReaderFactory) -> windows_core::Result<R>>(callback: F) -> windows_core::Result<R> {
                static SHARED: windows_core::imp::FactoryCache<DataReader, IDataReaderFactory> = windows_core::imp::FactoryCache::new();
                SHARED.call(callback)
            }
        }
        impl windows_core::RuntimeType for DataReader {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<Self, IDataReader>();
        }
        unsafe impl windows_core::Interface for DataReader {
            type Vtable = <IDataReader as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IDataReader as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl windows_core::RuntimeName for DataReader {
            const NAME: &'static str = "Windows.Storage.Streams.DataReader";
        }
        unsafe impl Send for DataReader {}
        unsafe impl Sync for DataReader {}
        pub type DataReaderLoadOperation = windows_future::IAsyncOperation<u32>;
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct DataWriter(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(DataWriter, windows_core::IUnknown, windows_core::IInspectable, IDataWriter);
        windows_core::imp::required_hierarchy!(DataWriter, super::super::Foundation::IClosable);
        impl DataWriter {
            pub fn new() -> windows_core::Result<Self> {
                Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
            }
            fn IActivationFactory<R, F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>>(callback: F) -> windows_core::Result<R> {
                static SHARED: windows_core::imp::FactoryCache<DataWriter, windows_core::imp::IGenericFactory> = windows_core::imp::FactoryCache::new();
                SHARED.call(callback)
            }
            pub fn Close(&self) -> windows_core::Result<()> {
                let this = &windows_core::Interface::cast::<super::super::Foundation::IClosable>(self)?;
                unsafe { (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this)).ok() }
            }
            pub fn WriteBytes(&self, value: &[u8]) -> windows_core::Result<()> {
                unsafe { (windows_core::Interface::vtable(self).WriteBytes)(windows_core::Interface::as_raw(self), value.len().try_into().unwrap(), value.as_ptr()).ok() }
            }
            pub fn DetachBuffer(&self) -> windows_core::Result<IBuffer> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).DetachBuffer)(windows_core::Interface::as_raw(self), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                }
            }
        }
        impl windows_core::RuntimeType for DataWriter {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<Self, IDataWriter>();
        }
        unsafe impl windows_core::Interface for DataWriter {
            type Vtable = <IDataWriter as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IDataWriter as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl windows_core::RuntimeName for DataWriter {
            const NAME: &'static str = "Windows.Storage.Streams.DataWriter";
        }
        unsafe impl Send for DataWriter {}
        unsafe impl Sync for DataWriter {}
        windows_core::imp::define_winrt_interface!(IBuffer, IBuffer_Vtbl, 0x905a0fe0_bc53_11df_8c49_001e4fc686da, b"Windows.Storage.Streams.IBuffer");
        windows_core::imp::interface_hierarchy!(IBuffer, windows_core::IUnknown, windows_core::IInspectable);
        impl IBuffer {
            pub fn Length(&self) -> windows_core::Result<u32> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).Length)(windows_core::Interface::as_raw(self), &mut result__).map(|| result__)
                }
            }
        }
        impl windows_core::RuntimeName for IBuffer {
            const NAME: &'static str = "Windows.Storage.Streams.IBuffer";
        }
        #[repr(C)]
        #[doc(hidden)]
        pub struct IBuffer_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            Capacity: usize,
            pub Length: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
            SetLength: usize,
        }
        windows_core::imp::define_winrt_interface!(IContentTypeProvider, IContentTypeProvider_Vtbl, 0x97d098a5_3b99_4de9_88a5_e11d2f50c795, b"Windows.Storage.Streams.IContentTypeProvider");
        windows_core::imp::interface_hierarchy!(IContentTypeProvider, windows_core::IUnknown, windows_core::IInspectable);
        impl IContentTypeProvider {
        }
        impl windows_core::RuntimeName for IContentTypeProvider {
            const NAME: &'static str = "Windows.Storage.Streams.IContentTypeProvider";
        }
        #[repr(C)]
        #[doc(hidden)]
        pub struct IContentTypeProvider_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            ContentType: usize,
        }
        windows_core::imp::define_winrt_interface!(IDataReader, IDataReader_Vtbl, 0xe2b50029_b4c1_4314_a4b8_fb813a2f275e, b"Windows.Storage.Streams.IDataReader");
        windows_core::imp::interface_hierarchy!(IDataReader, windows_core::IUnknown, windows_core::IInspectable);
        impl IDataReader {
            pub fn ReadBytes(&self, value: &mut [u8]) -> windows_core::Result<()> {
                unsafe { (windows_core::Interface::vtable(self).ReadBytes)(windows_core::Interface::as_raw(self), value.len().try_into().unwrap(), value.as_mut_ptr()).ok() }
            }
            pub fn LoadAsync(&self, count: u32) -> windows_core::Result<DataReaderLoadOperation> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).LoadAsync)(windows_core::Interface::as_raw(self), count, &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn DetachBuffer(&self) -> windows_core::Result<IBuffer> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).DetachBuffer)(windows_core::Interface::as_raw(self), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                }
            }
        }
        impl windows_core::RuntimeName for IDataReader {
            const NAME: &'static str = "Windows.Storage.Streams.IDataReader";
        }
        windows_core::imp::define_winrt_interface!(IDataReaderFactory, IDataReaderFactory_Vtbl, 0xd7527847_57da_4e15_914c_06806699a098, b"Windows.Storage.Streams.IDataReaderFactory");
        #[repr(C)]
        #[doc(hidden)]
        pub struct IDataReaderFactory_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub CreateDataReader: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
        }
        #[repr(C)]
        #[doc(hidden)]
        pub struct IDataReader_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            UnconsumedBufferLength: usize,
            UnicodeEncoding: usize,
            SetUnicodeEncoding: usize,
            ByteOrder: usize,
            SetByteOrder: usize,
            InputStreamOptions: usize,
            SetInputStreamOptions: usize,
            ReadByte: usize,
            pub ReadBytes: unsafe extern "system" fn(*mut core::ffi::c_void, u32, *mut u8) -> windows_core::HRESULT,
            ReadBuffer: usize,
            ReadBoolean: usize,
            ReadGuid: usize,
            ReadInt16: usize,
            ReadInt32: usize,
            ReadInt64: usize,
            ReadUInt16: usize,
            ReadUInt32: usize,
            ReadUInt64: usize,
            ReadSingle: usize,
            ReadDouble: usize,
            ReadString: usize,
            ReadDateTime: usize,
            ReadTimeSpan: usize,
            pub LoadAsync: unsafe extern "system" fn(*mut core::ffi::c_void, u32, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub DetachBuffer: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            DetachStream: usize,
        }
        windows_core::imp::define_winrt_interface!(IDataWriter, IDataWriter_Vtbl, 0x64b89265_d341_4922_b38a_dd4af8808c4e, b"Windows.Storage.Streams.IDataWriter");
        windows_core::imp::interface_hierarchy!(IDataWriter, windows_core::IUnknown, windows_core::IInspectable);
        impl IDataWriter {
            pub fn WriteBytes(&self, value: &[u8]) -> windows_core::Result<()> {
                unsafe { (windows_core::Interface::vtable(self).WriteBytes)(windows_core::Interface::as_raw(self), value.len().try_into().unwrap(), value.as_ptr()).ok() }
            }
            pub fn DetachBuffer(&self) -> windows_core::Result<IBuffer> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).DetachBuffer)(windows_core::Interface::as_raw(self), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                }
            }
        }
        impl windows_core::RuntimeName for IDataWriter {
            const NAME: &'static str = "Windows.Storage.Streams.IDataWriter";
        }
        #[repr(C)]
        #[doc(hidden)]
        pub struct IDataWriter_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            UnstoredBufferLength: usize,
            UnicodeEncoding: usize,
            SetUnicodeEncoding: usize,
            ByteOrder: usize,
            SetByteOrder: usize,
            WriteByte: usize,
            pub WriteBytes: unsafe extern "system" fn(*mut core::ffi::c_void, u32, *const u8) -> windows_core::HRESULT,
            WriteBuffer: usize,
            WriteBufferRange: usize,
            WriteBoolean: usize,
            WriteGuid: usize,
            WriteInt16: usize,
            WriteInt32: usize,
            WriteInt64: usize,
            WriteUInt16: usize,
            WriteUInt32: usize,
            WriteUInt64: usize,
            WriteSingle: usize,
            WriteDouble: usize,
            WriteDateTime: usize,
            WriteTimeSpan: usize,
            WriteString: usize,
            MeasureString: usize,
            StoreAsync: usize,
            FlushAsync: usize,
            pub DetachBuffer: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            DetachStream: usize,
        }
        windows_core::imp::define_winrt_interface!(IInputStream, IInputStream_Vtbl, 0x905a0fe2_bc53_11df_8c49_001e4fc686da, b"Windows.Storage.Streams.IInputStream");
        windows_core::imp::interface_hierarchy!(IInputStream, windows_core::IUnknown, windows_core::IInspectable);
        windows_core::imp::required_hierarchy!(IInputStream, super::super::Foundation::IClosable);
        impl IInputStream {
            pub fn Close(&self) -> windows_core::Result<()> {
                let this = &windows_core::Interface::cast::<super::super::Foundation::IClosable>(self)?;
                unsafe { (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this)).ok() }
            }
        }
        impl windows_core::RuntimeName for IInputStream {
            const NAME: &'static str = "Windows.Storage.Streams.IInputStream";
        }
        #[repr(C)]
        #[doc(hidden)]
        pub struct IInputStream_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            ReadAsync: usize,
        }
        windows_core::imp::define_winrt_interface!(IOutputStream, IOutputStream_Vtbl, 0x905a0fe6_bc53_11df_8c49_001e4fc686da, b"Windows.Storage.Streams.IOutputStream");
        windows_core::imp::interface_hierarchy!(IOutputStream, windows_core::IUnknown, windows_core::IInspectable);
        windows_core::imp::required_hierarchy!(IOutputStream, super::super::Foundation::IClosable);
        impl IOutputStream {
            pub fn Close(&self) -> windows_core::Result<()> {
                let this = &windows_core::Interface::cast::<super::super::Foundation::IClosable>(self)?;
                unsafe { (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this)).ok() }
            }
        }
        impl windows_core::RuntimeName for IOutputStream {
            const NAME: &'static str = "Windows.Storage.Streams.IOutputStream";
        }
        #[repr(C)]
        #[doc(hidden)]
        pub struct IOutputStream_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            WriteAsync: usize,
            FlushAsync: usize,
        }
        windows_core::imp::define_winrt_interface!(IRandomAccessStream, IRandomAccessStream_Vtbl, 0x905a0fe1_bc53_11df_8c49_001e4fc686da, b"Windows.Storage.Streams.IRandomAccessStream");
        windows_core::imp::interface_hierarchy!(IRandomAccessStream, windows_core::IUnknown, windows_core::IInspectable);
        windows_core::imp::required_hierarchy!(IRandomAccessStream, super::super::Foundation::IClosable, IInputStream, IOutputStream);
        impl IRandomAccessStream {
            pub fn Size(&self) -> windows_core::Result<u64> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).Size)(windows_core::Interface::as_raw(self), &mut result__).map(|| result__)
                }
            }
            pub fn GetInputStreamAt(&self, position: u64) -> windows_core::Result<IInputStream> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetInputStreamAt)(windows_core::Interface::as_raw(self), position, &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn Position(&self) -> windows_core::Result<u64> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).Position)(windows_core::Interface::as_raw(self), &mut result__).map(|| result__)
                }
            }
            pub fn Seek(&self, position: u64) -> windows_core::Result<()> {
                unsafe { (windows_core::Interface::vtable(self).Seek)(windows_core::Interface::as_raw(self), position).ok() }
            }
            pub fn Close(&self) -> windows_core::Result<()> {
                let this = &windows_core::Interface::cast::<super::super::Foundation::IClosable>(self)?;
                unsafe { (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this)).ok() }
            }
        }
        impl windows_core::RuntimeName for IRandomAccessStream {
            const NAME: &'static str = "Windows.Storage.Streams.IRandomAccessStream";
        }
        windows_core::imp::define_winrt_interface!(IRandomAccessStreamWithContentType, IRandomAccessStreamWithContentType_Vtbl, 0xcc254827_4b3d_438f_9232_10c76bc7e038, b"Windows.Storage.Streams.IRandomAccessStreamWithContentType");
        windows_core::imp::interface_hierarchy!(IRandomAccessStreamWithContentType, windows_core::IUnknown, windows_core::IInspectable);
        windows_core::imp::required_hierarchy!(IRandomAccessStreamWithContentType, super::super::Foundation::IClosable, IContentTypeProvider, IInputStream, IOutputStream, IRandomAccessStream);
        impl IRandomAccessStreamWithContentType {
            pub fn Close(&self) -> windows_core::Result<()> {
                let this = &windows_core::Interface::cast::<super::super::Foundation::IClosable>(self)?;
                unsafe { (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this)).ok() }
            }
            pub fn Size(&self) -> windows_core::Result<u64> {
                let this = &windows_core::Interface::cast::<IRandomAccessStream>(self)?;
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).Size)(windows_core::Interface::as_raw(this), &mut result__).map(|| result__)
                }
            }
            pub fn GetInputStreamAt(&self, position: u64) -> windows_core::Result<IInputStream> {
                let this = &windows_core::Interface::cast::<IRandomAccessStream>(self)?;
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).GetInputStreamAt)(windows_core::Interface::as_raw(this), position, &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn Position(&self) -> windows_core::Result<u64> {
                let this = &windows_core::Interface::cast::<IRandomAccessStream>(self)?;
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).Position)(windows_core::Interface::as_raw(this), &mut result__).map(|| result__)
                }
            }
            pub fn Seek(&self, position: u64) -> windows_core::Result<()> {
                let this = &windows_core::Interface::cast::<IRandomAccessStream>(self)?;
                unsafe { (windows_core::Interface::vtable(this).Seek)(windows_core::Interface::as_raw(this), position).ok() }
            }
        }
        impl windows_core::RuntimeName for IRandomAccessStreamWithContentType {
            const NAME: &'static str = "Windows.Storage.Streams.IRandomAccessStreamWithContentType";
        }
        #[repr(C)]
        #[doc(hidden)]
        pub struct IRandomAccessStreamWithContentType_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
        }
        #[repr(C)]
        #[doc(hidden)]
        pub struct IRandomAccessStream_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub Size: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
            SetSize: usize,
            pub GetInputStreamAt: unsafe extern "system" fn(*mut core::ffi::c_void, u64, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            GetOutputStreamAt: usize,
            pub Position: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
            pub Seek: unsafe extern "system" fn(*mut core::ffi::c_void, u64) -> windows_core::HRESULT,
            CloneStream: usize,
            CanRead: usize,
            CanWrite: usize,
        }
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct InputStreamOptions(pub u32);
        impl InputStreamOptions {
            pub const None: Self = Self(0);
            pub const Partial: Self = Self(1);
            pub const ReadAhead: Self = Self(2);
        }
        impl windows_core::imp::TypeKind for InputStreamOptions {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for InputStreamOptions {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.Streams.InputStreamOptions;u4)");
            const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.Streams.InputStreamOptions");
        }
        impl InputStreamOptions {
            pub const fn contains(&self, other: Self) -> bool {
                self.0 & other.0 == other.0
            }
        }
        impl core::ops::BitOr for InputStreamOptions {
            type Output = Self;
            fn bitor(self, other: Self) -> Self {
                Self(self.0 | other.0)
            }
        }
        impl core::ops::BitAnd for InputStreamOptions {
            type Output = Self;
            fn bitand(self, other: Self) -> Self {
                Self(self.0 & other.0)
            }
        }
        impl core::ops::BitOrAssign for InputStreamOptions {
            fn bitor_assign(&mut self, other: Self) {
                self.0.bitor_assign(other.0);
            }
        }
        impl core::ops::BitAndAssign for InputStreamOptions {
            fn bitand_assign(&mut self, other: Self) {
                self.0.bitand_assign(other.0);
            }
        }
        impl core::ops::Not for InputStreamOptions {
            type Output = Self;
            fn not(self) -> Self {
                Self(self.0.not())
            }
        }
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct UnicodeEncoding(pub i32);
        impl UnicodeEncoding {
            pub const Utf8: Self = Self(0);
            pub const Utf16LE: Self = Self(1);
            pub const Utf16BE: Self = Self(2);
        }
        impl windows_core::imp::TypeKind for UnicodeEncoding {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for UnicodeEncoding {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.Streams.UnicodeEncoding;i4)");
            const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.Streams.UnicodeEncoding");
        }
    }
}
pub mod Win32 {
    pub mod Foundation {
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
        pub struct COLORREF(pub u32);
        #[inline]
        pub unsafe fn CloseHandle(hobject: HANDLE) -> windows_core::Result<()> {
            windows_core::link!("kernel32.dll" "system" fn CloseHandle(hobject : HANDLE) -> windows_core::BOOL);
            unsafe { CloseHandle(hobject).ok() }
        }
        pub const E_NOINTERFACE: windows_core::HRESULT = windows_core::HRESULT(0x80004002_u32 as _);
        pub const E_POINTER: windows_core::HRESULT = windows_core::HRESULT(0x80004003_u32 as _);
        pub type FARPROC = Option<unsafe extern "system" fn() -> isize>;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct FILETIME {
            pub dwLowDateTime: u32,
            pub dwHighDateTime: u32,
        }
        #[inline]
        pub unsafe fn FreeLibrary(hlibmodule: HMODULE) -> windows_core::Result<()> {
            windows_core::link!("kernel32.dll" "system" fn FreeLibrary(hlibmodule : HMODULE) -> windows_core::BOOL);
            unsafe { FreeLibrary(hlibmodule).ok() }
        }
        #[inline]
        pub unsafe fn GetLastError() -> WIN32_ERROR {
            windows_core::link!("kernel32.dll" "system" fn GetLastError() -> WIN32_ERROR);
            unsafe { GetLastError() }
        }
        #[inline]
        pub unsafe fn GlobalFree(hmem: Option<HGLOBAL>) -> windows_core::Result<HGLOBAL> {
            windows_core::link!("kernel32.dll" "system" fn GlobalFree(hmem : HGLOBAL) -> HGLOBAL);
            let result__ = unsafe { GlobalFree(hmem.unwrap_or(core::mem::zeroed()) as _) };
            (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
        }
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct HANDLE(pub *mut core::ffi::c_void);
        impl Default for HANDLE {
            fn default() -> Self {
                Self(core::ptr::null_mut())
            }
        }
        impl HANDLE {
            pub fn is_invalid(&self) -> bool {
                self.0 == -1 as _ || self.0 == 0 as _
            }
        }
        impl windows_core::Free for HANDLE {
            #[inline]
            unsafe fn free(&mut self) {
                if !self.is_invalid() {
                    windows_core::link!("kernel32.dll" "system" fn CloseHandle(hobject : *mut core::ffi::c_void) -> i32);
                    unsafe {
                        CloseHandle(self.0);
                    }
                }
            }
        }
        impl From<HWND> for HANDLE {
            fn from(value: HWND) -> Self {
                Self(value.0)
            }
        }
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct HANDLE_FLAGS(pub u32);
        impl HANDLE_FLAGS {
            pub const fn contains(&self, other: Self) -> bool {
                self.0 & other.0 == other.0
            }
        }
        impl core::ops::BitOr for HANDLE_FLAGS {
            type Output = Self;
            fn bitor(self, other: Self) -> Self {
                Self(self.0 | other.0)
            }
        }
        impl core::ops::BitAnd for HANDLE_FLAGS {
            type Output = Self;
            fn bitand(self, other: Self) -> Self {
                Self(self.0 & other.0)
            }
        }
        impl core::ops::BitOrAssign for HANDLE_FLAGS {
            fn bitor_assign(&mut self, other: Self) {
                self.0.bitor_assign(other.0);
            }
        }
        impl core::ops::BitAndAssign for HANDLE_FLAGS {
            fn bitand_assign(&mut self, other: Self) {
                self.0.bitand_assign(other.0);
            }
        }
        impl core::ops::Not for HANDLE_FLAGS {
            type Output = Self;
            fn not(self) -> Self {
                Self(self.0.not())
            }
        }
        pub const HANDLE_FLAG_INHERIT: HANDLE_FLAGS = HANDLE_FLAGS(1);
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct HGLOBAL(pub *mut core::ffi::c_void);
        impl Default for HGLOBAL {
            fn default() -> Self {
                Self(core::ptr::null_mut())
            }
        }
        impl HGLOBAL {
            pub fn is_invalid(&self) -> bool {
                self.0 == -1 as _ || self.0 == 0 as _
            }
        }
        impl windows_core::Free for HGLOBAL {
            #[inline]
            unsafe fn free(&mut self) {
                if !self.is_invalid() {
                    windows_core::link!("kernel32.dll" "system" fn GlobalFree(hmem : *mut core::ffi::c_void) -> *mut core::ffi::c_void);
                    unsafe {
                        GlobalFree(self.0);
                    }
                }
            }
        }
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct HINSTANCE(pub *mut core::ffi::c_void);
        impl Default for HINSTANCE {
            fn default() -> Self {
                Self(core::ptr::null_mut())
            }
        }
        impl HINSTANCE {
            pub fn is_invalid(&self) -> bool {
                self.0.is_null()
            }
        }
        impl windows_core::Free for HINSTANCE {
            #[inline]
            unsafe fn free(&mut self) {
                if !self.is_invalid() {
                    windows_core::link!("kernel32.dll" "system" fn FreeLibrary(hlibmodule : *mut core::ffi::c_void) -> i32);
                    unsafe {
                        FreeLibrary(self.0);
                    }
                }
            }
        }
        impl windows_core::imp::CanInto<HMODULE> for HINSTANCE {}
        impl From<HMODULE> for HINSTANCE {
            fn from(value: HMODULE) -> Self {
                Self(value.0)
            }
        }
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct HLOCAL(pub *mut core::ffi::c_void);
        impl Default for HLOCAL {
            fn default() -> Self {
                Self(core::ptr::null_mut())
            }
        }
        impl HLOCAL {
            pub fn is_invalid(&self) -> bool {
                self.0 == -1 as _ || self.0 == 0 as _
            }
        }
        impl windows_core::Free for HLOCAL {
            #[inline]
            unsafe fn free(&mut self) {
                if !self.is_invalid() {
                    windows_core::link!("kernel32.dll" "system" fn LocalFree(hmem : *mut core::ffi::c_void) -> *mut core::ffi::c_void);
                    unsafe {
                        LocalFree(self.0);
                    }
                }
            }
        }
        impl From<HINSTANCE> for HMODULE {
            fn from(value: HINSTANCE) -> Self {
                Self(value.0)
            }
        }
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct HMODULE(pub *mut core::ffi::c_void);
        impl Default for HMODULE {
            fn default() -> Self {
                Self(core::ptr::null_mut())
            }
        }
        impl HMODULE {
            pub fn is_invalid(&self) -> bool {
                self.0.is_null()
            }
        }
        impl windows_core::Free for HMODULE {
            #[inline]
            unsafe fn free(&mut self) {
                if !self.is_invalid() {
                    windows_core::link!("kernel32.dll" "system" fn FreeLibrary(hlibmodule : *mut core::ffi::c_void) -> i32);
                    unsafe {
                        FreeLibrary(self.0);
                    }
                }
            }
        }
        impl windows_core::imp::CanInto<HINSTANCE> for HMODULE {}
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct HWND(pub *mut core::ffi::c_void);
        impl Default for HWND {
            fn default() -> Self {
                Self(core::ptr::null_mut())
            }
        }
        impl HWND {
            pub fn is_invalid(&self) -> bool {
                self.0.is_null()
            }
        }
        impl windows_core::imp::CanInto<HANDLE> for HWND {}
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
        pub struct LPARAM(pub isize);
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
        pub struct LRESULT(pub isize);
        #[inline]
        pub unsafe fn LocalFree(hmem: Option<HLOCAL>) -> HLOCAL {
            windows_core::link!("kernel32.dll" "system" fn LocalFree(hmem : HLOCAL) -> HLOCAL);
            unsafe { LocalFree(hmem.unwrap_or(core::mem::zeroed()) as _) }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct POINT {
            pub x: i32,
            pub y: i32,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct POINTS {
            pub x: i16,
            pub y: i16,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct RECT {
            pub left: i32,
            pub top: i32,
            pub right: i32,
            pub bottom: i32,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct SYSTEMTIME {
            pub wYear: u16,
            pub wMonth: u16,
            pub wDayOfWeek: u16,
            pub wDay: u16,
            pub wHour: u16,
            pub wMinute: u16,
            pub wSecond: u16,
            pub wMilliseconds: u16,
        }
        pub const S_OK: windows_core::HRESULT = windows_core::HRESULT(0x0_u32 as _);
        #[inline]
        pub unsafe fn SetHandleInformation(hobject: HANDLE, dwmask: u32, dwflags: HANDLE_FLAGS) -> windows_core::Result<()> {
            windows_core::link!("kernel32.dll" "system" fn SetHandleInformation(hobject : HANDLE, dwmask : u32, dwflags : HANDLE_FLAGS) -> windows_core::BOOL);
            unsafe { SetHandleInformation(hobject, dwmask, dwflags).ok() }
        }
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct WAIT_EVENT(pub u32);
        pub const WAIT_FAILED: WAIT_EVENT = WAIT_EVENT(4294967295);
        pub use windows_core::WIN32_ERROR;
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
        pub struct WPARAM(pub usize);
    }
    pub mod Globalization {
        pub const CP_ACP: u32 = 0;
        #[inline]
        pub unsafe fn GetUserDefaultLocaleName(lplocalename: &mut [u16]) -> i32 {
            windows_core::link!("kernel32.dll" "system" fn GetUserDefaultLocaleName(lplocalename : windows_core::PWSTR, cchlocalename : i32) -> i32);
            unsafe { GetUserDefaultLocaleName(core::mem::transmute(lplocalename.as_mut_ptr()), lplocalename.len().try_into().unwrap()) }
        }
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct MULTI_BYTE_TO_WIDE_CHAR_FLAGS(pub u32);
        impl MULTI_BYTE_TO_WIDE_CHAR_FLAGS {
            pub const fn contains(&self, other: Self) -> bool {
                self.0 & other.0 == other.0
            }
        }
        impl core::ops::BitOr for MULTI_BYTE_TO_WIDE_CHAR_FLAGS {
            type Output = Self;
            fn bitor(self, other: Self) -> Self {
                Self(self.0 | other.0)
            }
        }
        impl core::ops::BitAnd for MULTI_BYTE_TO_WIDE_CHAR_FLAGS {
            type Output = Self;
            fn bitand(self, other: Self) -> Self {
                Self(self.0 & other.0)
            }
        }
        impl core::ops::BitOrAssign for MULTI_BYTE_TO_WIDE_CHAR_FLAGS {
            fn bitor_assign(&mut self, other: Self) {
                self.0.bitor_assign(other.0);
            }
        }
        impl core::ops::BitAndAssign for MULTI_BYTE_TO_WIDE_CHAR_FLAGS {
            fn bitand_assign(&mut self, other: Self) {
                self.0.bitand_assign(other.0);
            }
        }
        impl core::ops::Not for MULTI_BYTE_TO_WIDE_CHAR_FLAGS {
            type Output = Self;
            fn not(self) -> Self {
                Self(self.0.not())
            }
        }
        #[inline]
        pub unsafe fn MultiByteToWideChar(codepage: u32, dwflags: MULTI_BYTE_TO_WIDE_CHAR_FLAGS, lpmultibytestr: &[u8], mut lpwidecharstr: Option<&mut [u16]>) -> i32 {
            windows_core::link!("kernel32.dll" "system" fn MultiByteToWideChar(codepage : u32, dwflags : MULTI_BYTE_TO_WIDE_CHAR_FLAGS, lpmultibytestr : windows_core::PCSTR, cbmultibyte : i32, lpwidecharstr : windows_core::PWSTR, cchwidechar : i32) -> i32);
            unsafe { MultiByteToWideChar(codepage, dwflags, core::mem::transmute(lpmultibytestr.as_ptr()), lpmultibytestr.len().try_into().unwrap(), core::mem::transmute(lpwidecharstr.as_deref_mut().map_or(core::ptr::null_mut(), |slice| slice.as_mut_ptr())), lpwidecharstr.as_deref().map_or(0, |slice| slice.len().try_into().unwrap())) }
        }
    }
    pub mod Graphics {
        pub mod DirectWrite {
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, PartialEq)]
            pub struct DWRITE_CLUSTER_METRICS {
                pub width: f32,
                pub length: u16,
                pub _bitfield: u16,
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, PartialEq)]
            pub struct DWRITE_COLOR_F {
                pub r: f32,
                pub g: f32,
                pub b: f32,
                pub a: f32,
            }
            #[repr(C)]
            #[derive(Clone, Debug, PartialEq)]
            pub struct DWRITE_COLOR_GLYPH_RUN {
                pub glyphRun: DWRITE_GLYPH_RUN,
                pub glyphRunDescription: *mut DWRITE_GLYPH_RUN_DESCRIPTION,
                pub baselineOriginX: f32,
                pub baselineOriginY: f32,
                pub runColor: DWRITE_COLOR_F,
                pub paletteIndex: u16,
            }
            impl Default for DWRITE_COLOR_GLYPH_RUN {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_FACTORY_TYPE(pub i32);
            pub const DWRITE_FACTORY_TYPE_SHARED: DWRITE_FACTORY_TYPE = DWRITE_FACTORY_TYPE(0);
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_FONT_METRICS {
                pub designUnitsPerEm: u16,
                pub ascent: u16,
                pub descent: u16,
                pub lineGap: i16,
                pub capHeight: u16,
                pub xHeight: u16,
                pub underlinePosition: i16,
                pub underlineThickness: u16,
                pub strikethroughPosition: i16,
                pub strikethroughThickness: u16,
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_FONT_METRICS1 {
                pub Base: DWRITE_FONT_METRICS,
                pub glyphBoxLeft: i16,
                pub glyphBoxTop: i16,
                pub glyphBoxRight: i16,
                pub glyphBoxBottom: i16,
                pub subscriptPositionX: i16,
                pub subscriptPositionY: i16,
                pub subscriptSizeX: i16,
                pub subscriptSizeY: i16,
                pub superscriptPositionX: i16,
                pub superscriptPositionY: i16,
                pub superscriptSizeX: i16,
                pub superscriptSizeY: i16,
                pub hasTypographicMetrics: windows_core::BOOL,
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_FONT_STRETCH(pub i32);
            pub const DWRITE_FONT_STRETCH_NORMAL: DWRITE_FONT_STRETCH = DWRITE_FONT_STRETCH(5);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_FONT_STYLE(pub i32);
            pub const DWRITE_FONT_STYLE_NORMAL: DWRITE_FONT_STYLE = DWRITE_FONT_STYLE(0);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_FONT_WEIGHT(pub i32);
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, PartialEq)]
            pub struct DWRITE_GLYPH_OFFSET {
                pub advanceOffset: f32,
                pub ascenderOffset: f32,
            }
            #[repr(C)]
            #[derive(Clone, Debug, PartialEq)]
            pub struct DWRITE_GLYPH_RUN {
                pub fontFace: core::mem::ManuallyDrop<Option<IDWriteFontFace>>,
                pub fontEmSize: f32,
                pub glyphCount: u32,
                pub glyphIndices: *const u16,
                pub glyphAdvances: *const f32,
                pub glyphOffsets: *const DWRITE_GLYPH_OFFSET,
                pub isSideways: windows_core::BOOL,
                pub bidiLevel: u32,
            }
            impl Default for DWRITE_GLYPH_RUN {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Eq, PartialEq)]
            pub struct DWRITE_GLYPH_RUN_DESCRIPTION {
                pub localeName: windows_core::PCWSTR,
                pub string: windows_core::PCWSTR,
                pub stringLength: u32,
                pub clusterMap: *const u16,
                pub textPosition: u32,
            }
            impl Default for DWRITE_GLYPH_RUN_DESCRIPTION {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_GRID_FIT_MODE(pub i32);
            pub const DWRITE_GRID_FIT_MODE_DEFAULT: DWRITE_GRID_FIT_MODE = DWRITE_GRID_FIT_MODE(0);
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, PartialEq)]
            pub struct DWRITE_HIT_TEST_METRICS {
                pub textPosition: u32,
                pub length: u32,
                pub left: f32,
                pub top: f32,
                pub width: f32,
                pub height: f32,
                pub bidiLevel: u32,
                pub isText: windows_core::BOOL,
                pub isTrimmed: windows_core::BOOL,
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, PartialEq)]
            pub struct DWRITE_INLINE_OBJECT_METRICS {
                pub width: f32,
                pub height: f32,
                pub baseline: f32,
                pub supportsSideways: windows_core::BOOL,
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_LINE_SPACING_METHOD(pub i32);
            pub const DWRITE_LINE_SPACING_METHOD_UNIFORM: DWRITE_LINE_SPACING_METHOD = DWRITE_LINE_SPACING_METHOD(1);
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, PartialEq)]
            pub struct DWRITE_MATRIX {
                pub m11: f32,
                pub m12: f32,
                pub m21: f32,
                pub m22: f32,
                pub dx: f32,
                pub dy: f32,
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_MEASURING_MODE(pub i32);
            pub const DWRITE_MEASURING_MODE_NATURAL: DWRITE_MEASURING_MODE = DWRITE_MEASURING_MODE(0);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_READING_DIRECTION(pub i32);
            pub const DWRITE_READING_DIRECTION_RIGHT_TO_LEFT: DWRITE_READING_DIRECTION = DWRITE_READING_DIRECTION(1);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_RENDERING_MODE(pub i32);
            pub const DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC: DWRITE_RENDERING_MODE = DWRITE_RENDERING_MODE(5);
            pub const DWRITE_TEXTURE_ALIASED_1x1: DWRITE_TEXTURE_TYPE = DWRITE_TEXTURE_TYPE(0);
            pub const DWRITE_TEXTURE_CLEARTYPE_3x1: DWRITE_TEXTURE_TYPE = DWRITE_TEXTURE_TYPE(1);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_TEXTURE_TYPE(pub i32);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_TEXT_ANTIALIAS_MODE(pub i32);
            pub const DWRITE_TEXT_ANTIALIAS_MODE_CLEARTYPE: DWRITE_TEXT_ANTIALIAS_MODE = DWRITE_TEXT_ANTIALIAS_MODE(0);
            pub const DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE: DWRITE_TEXT_ANTIALIAS_MODE = DWRITE_TEXT_ANTIALIAS_MODE(1);
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, PartialEq)]
            pub struct DWRITE_TEXT_METRICS {
                pub left: f32,
                pub top: f32,
                pub width: f32,
                pub widthIncludingTrailingWhitespace: f32,
                pub height: f32,
                pub layoutWidth: f32,
                pub layoutHeight: f32,
                pub maxBidiReorderingDepth: u32,
                pub lineCount: u32,
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_TEXT_RANGE {
                pub startPosition: u32,
                pub length: u32,
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_TRIMMING {
                pub granularity: DWRITE_TRIMMING_GRANULARITY,
                pub delimiter: u32,
                pub delimiterCount: u32,
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_TRIMMING_GRANULARITY(pub i32);
            pub const DWRITE_TRIMMING_GRANULARITY_CHARACTER: DWRITE_TRIMMING_GRANULARITY = DWRITE_TRIMMING_GRANULARITY(1);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWRITE_WORD_WRAPPING(pub i32);
            pub const DWRITE_WORD_WRAPPING_NO_WRAP: DWRITE_WORD_WRAPPING = DWRITE_WORD_WRAPPING(1);
            pub const DWRITE_WORD_WRAPPING_WRAP: DWRITE_WORD_WRAPPING = DWRITE_WORD_WRAPPING(0);
            #[inline]
            pub unsafe fn DWriteCreateFactory<T>(factorytype: DWRITE_FACTORY_TYPE) -> windows_core::Result<T>
            where
                T: windows_core::Interface,
            {
                windows_core::link!("dwrite.dll" "system" fn DWriteCreateFactory(factorytype : DWRITE_FACTORY_TYPE, iid : *const windows_core::GUID, factory : *mut *mut core::ffi::c_void) -> windows_core::HRESULT);
                let mut result__ = core::ptr::null_mut();
                unsafe { DWriteCreateFactory(factorytype, &T::IID, &mut result__).and_then(|| windows_core::imp::from_abi(result__)) }
            }
            windows_core::imp::define_interface!(IDWriteColorGlyphRunEnumerator, IDWriteColorGlyphRunEnumerator_Vtbl, 0xd31fbe17_f157_41a2_8d24_cb779e0560e8);
            windows_core::imp::interface_hierarchy!(IDWriteColorGlyphRunEnumerator, windows_core::IUnknown);
            impl IDWriteColorGlyphRunEnumerator {
                pub unsafe fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).MoveNext)(windows_core::Interface::as_raw(self), &mut result__).map(|| result__)
                    }
                }
                pub unsafe fn GetCurrentRun(&self) -> windows_core::Result<*mut DWRITE_COLOR_GLYPH_RUN> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GetCurrentRun)(windows_core::Interface::as_raw(self), &mut result__).map(|| result__)
                    }
                }
            }
            unsafe impl Send for IDWriteColorGlyphRunEnumerator {}
            unsafe impl Sync for IDWriteColorGlyphRunEnumerator {}
            impl windows_core::RuntimeName for IDWriteColorGlyphRunEnumerator {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IDWriteColorGlyphRunEnumerator_Vtbl {
                pub base__: windows_core::IUnknown_Vtbl,
                pub MoveNext: unsafe extern "system" fn(*mut core::ffi::c_void, *mut windows_core::BOOL) -> windows_core::HRESULT,
                pub GetCurrentRun: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut DWRITE_COLOR_GLYPH_RUN) -> windows_core::HRESULT,
            }
            windows_core::imp::define_interface!(IDWriteFactory, IDWriteFactory_Vtbl, 0xb859ee5a_d838_4b5b_a2e8_1adc7d93db48);
            windows_core::imp::interface_hierarchy!(IDWriteFactory, windows_core::IUnknown);
            impl IDWriteFactory {
                pub unsafe fn GetSystemFontCollection(&self, fontcollection: *mut Option<IDWriteFontCollection>, checkforupdates: bool) -> windows_core::Result<()> {
                    unsafe { (windows_core::Interface::vtable(self).GetSystemFontCollection)(windows_core::Interface::as_raw(self), fontcollection as _, checkforupdates.into()).ok() }
                }
                pub unsafe fn CreateTextFormat<P0, P1, P6>(&self, fontfamilyname: P0, fontcollection: P1, fontweight: DWRITE_FONT_WEIGHT, fontstyle: DWRITE_FONT_STYLE, fontstretch: DWRITE_FONT_STRETCH, fontsize: f32, localename: P6) -> windows_core::Result<IDWriteTextFormat>
                where
                    P0: windows_core::Param<windows_core::PCWSTR>,
                    P1: windows_core::Param<IDWriteFontCollection>,
                    P6: windows_core::Param<windows_core::PCWSTR>,
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CreateTextFormat)(windows_core::Interface::as_raw(self), fontfamilyname.param().abi(), fontcollection.param().abi(), fontweight, fontstyle, fontstretch, fontsize, localename.param().abi(), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub unsafe fn CreateTextLayout<P2>(&self, string: &[u16], textformat: P2, maxwidth: f32, maxheight: f32) -> windows_core::Result<IDWriteTextLayout>
                where
                    P2: windows_core::Param<IDWriteTextFormat>,
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CreateTextLayout)(windows_core::Interface::as_raw(self), core::mem::transmute(string.as_ptr()), string.len().try_into().unwrap(), textformat.param().abi(), maxwidth, maxheight, &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub unsafe fn CreateEllipsisTrimmingSign<P0>(&self, textformat: P0) -> windows_core::Result<IDWriteInlineObject>
                where
                    P0: windows_core::Param<IDWriteTextFormat>,
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CreateEllipsisTrimmingSign)(windows_core::Interface::as_raw(self), textformat.param().abi(), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub unsafe fn CreateGlyphRunAnalysis(&self, glyphrun: *const DWRITE_GLYPH_RUN, pixelsperdip: f32, transform: Option<*const DWRITE_MATRIX>, renderingmode: DWRITE_RENDERING_MODE, measuringmode: DWRITE_MEASURING_MODE, baselineoriginx: f32, baselineoriginy: f32) -> windows_core::Result<IDWriteGlyphRunAnalysis> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CreateGlyphRunAnalysis)(windows_core::Interface::as_raw(self), glyphrun, pixelsperdip, transform.unwrap_or(core::mem::zeroed()) as _, renderingmode, measuringmode, baselineoriginx, baselineoriginy, &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            unsafe impl Send for IDWriteFactory {}
            unsafe impl Sync for IDWriteFactory {}
            impl windows_core::RuntimeName for IDWriteFactory {}
            windows_core::imp::define_interface!(IDWriteFactory1, IDWriteFactory1_Vtbl, 0x30572f99_dac6_41db_a16e_0486307e606a);
            impl core::ops::Deref for IDWriteFactory1 {
                type Target = IDWriteFactory;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            windows_core::imp::interface_hierarchy!(IDWriteFactory1, windows_core::IUnknown, IDWriteFactory);
            impl IDWriteFactory1 {
            }
            unsafe impl Send for IDWriteFactory1 {}
            unsafe impl Sync for IDWriteFactory1 {}
            impl windows_core::RuntimeName for IDWriteFactory1 {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IDWriteFactory1_Vtbl {
                pub base__: IDWriteFactory_Vtbl,
                GetEudcFontCollection: usize,
                CreateCustomRenderingParams: usize,
            }
            windows_core::imp::define_interface!(IDWriteFactory2, IDWriteFactory2_Vtbl, 0x0439fc60_ca44_4994_8dee_3a9af7b732ec);
            impl core::ops::Deref for IDWriteFactory2 {
                type Target = IDWriteFactory1;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            windows_core::imp::interface_hierarchy!(IDWriteFactory2, windows_core::IUnknown, IDWriteFactory, IDWriteFactory1);
            impl IDWriteFactory2 {
                pub unsafe fn TranslateColorGlyphRun(&self, baselineoriginx: f32, baselineoriginy: f32, glyphrun: *const DWRITE_GLYPH_RUN, glyphrundescription: Option<*const DWRITE_GLYPH_RUN_DESCRIPTION>, measuringmode: DWRITE_MEASURING_MODE, worldtodevicetransform: Option<*const DWRITE_MATRIX>, colorpaletteindex: u32) -> windows_core::Result<IDWriteColorGlyphRunEnumerator> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).TranslateColorGlyphRun)(windows_core::Interface::as_raw(self), baselineoriginx, baselineoriginy, glyphrun, glyphrundescription.unwrap_or(core::mem::zeroed()) as _, measuringmode, worldtodevicetransform.unwrap_or(core::mem::zeroed()) as _, colorpaletteindex, &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub unsafe fn CreateGlyphRunAnalysis(&self, glyphrun: *const DWRITE_GLYPH_RUN, transform: Option<*const DWRITE_MATRIX>, renderingmode: DWRITE_RENDERING_MODE, measuringmode: DWRITE_MEASURING_MODE, gridfitmode: DWRITE_GRID_FIT_MODE, antialiasmode: DWRITE_TEXT_ANTIALIAS_MODE, baselineoriginx: f32, baselineoriginy: f32) -> windows_core::Result<IDWriteGlyphRunAnalysis> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CreateGlyphRunAnalysis)(windows_core::Interface::as_raw(self), glyphrun, transform.unwrap_or(core::mem::zeroed()) as _, renderingmode, measuringmode, gridfitmode, antialiasmode, baselineoriginx, baselineoriginy, &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            unsafe impl Send for IDWriteFactory2 {}
            unsafe impl Sync for IDWriteFactory2 {}
            impl windows_core::RuntimeName for IDWriteFactory2 {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IDWriteFactory2_Vtbl {
                pub base__: IDWriteFactory1_Vtbl,
                GetSystemFontFallback: usize,
                CreateFontFallbackBuilder: usize,
                pub TranslateColorGlyphRun: unsafe extern "system" fn(*mut core::ffi::c_void, f32, f32, *const DWRITE_GLYPH_RUN, *const DWRITE_GLYPH_RUN_DESCRIPTION, DWRITE_MEASURING_MODE, *const DWRITE_MATRIX, u32, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
                CreateCustomRenderingParams: usize,
                pub CreateGlyphRunAnalysis: unsafe extern "system" fn(*mut core::ffi::c_void, *const DWRITE_GLYPH_RUN, *const DWRITE_MATRIX, DWRITE_RENDERING_MODE, DWRITE_MEASURING_MODE, DWRITE_GRID_FIT_MODE, DWRITE_TEXT_ANTIALIAS_MODE, f32, f32, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            }
            #[repr(C)]
            #[doc(hidden)]
            pub struct IDWriteFactory_Vtbl {
                pub base__: windows_core::IUnknown_Vtbl,
                pub GetSystemFontCollection: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void, windows_core::BOOL) -> windows_core::HRESULT,
                CreateCustomFontCollection: usize,
                RegisterFontCollectionLoader: usize,
                UnregisterFontCollectionLoader: usize,
                CreateFontFileReference: usize,
                CreateCustomFontFileReference: usize,
                CreateFontFace: usize,
                CreateRenderingParams: usize,
                CreateMonitorRenderingParams: usize,
                CreateCustomRenderingParams: usize,
                RegisterFontFileLoader: usize,
                UnregisterFontFileLoader: usize,
                pub CreateTextFormat: unsafe extern "system" fn(*mut core::ffi::c_void, windows_core::PCWSTR, *mut core::ffi::c_void, DWRITE_FONT_WEIGHT, DWRITE_FONT_STYLE, DWRITE_FONT_STRETCH, f32, windows_core::PCWSTR, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
                CreateTypography: usize,
                GetGdiInterop: usize,
                pub CreateTextLayout: unsafe extern "system" fn(*mut core::ffi::c_void, windows_core::PCWSTR, u32, *mut core::ffi::c_void, f32, f32, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
                CreateGdiCompatibleTextLayout: usize,
                pub CreateEllipsisTrimmingSign: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
                CreateTextAnalyzer: usize,
                CreateNumberSubstitution: usize,
                pub CreateGlyphRunAnalysis: unsafe extern "system" fn(*mut core::ffi::c_void, *const DWRITE_GLYPH_RUN, f32, *const DWRITE_MATRIX, DWRITE_RENDERING_MODE, DWRITE_MEASURING_MODE, f32, f32, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            }
            windows_core::imp::define_interface!(IDWriteFontCollection, IDWriteFontCollection_Vtbl, 0xa84cee02_3eea_4eee_a827_87c1a02a0fcc);
            windows_core::imp::interface_hierarchy!(IDWriteFontCollection, windows_core::IUnknown);
            impl IDWriteFontCollection {
                pub unsafe fn FindFamilyName<P0>(&self, familyname: P0, index: *mut u32, exists: *mut windows_core::BOOL) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<windows_core::PCWSTR>,
                {
                    unsafe { (windows_core::Interface::vtable(self).FindFamilyName)(windows_core::Interface::as_raw(self), familyname.param().abi(), index as _, exists as _).ok() }
                }
            }
            unsafe impl Send for IDWriteFontCollection {}
            unsafe impl Sync for IDWriteFontCollection {}
            impl windows_core::RuntimeName for IDWriteFontCollection {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IDWriteFontCollection_Vtbl {
                pub base__: windows_core::IUnknown_Vtbl,
                GetFontFamilyCount: usize,
                GetFontFamily: usize,
                pub FindFamilyName: unsafe extern "system" fn(*mut core::ffi::c_void, windows_core::PCWSTR, *mut u32, *mut windows_core::BOOL) -> windows_core::HRESULT,
                GetFontFromFontFace: usize,
            }
            windows_core::imp::define_interface!(IDWriteFontFace, IDWriteFontFace_Vtbl, 0x5f49804d_7024_4d43_bfa9_d25984f53849);
            windows_core::imp::interface_hierarchy!(IDWriteFontFace, windows_core::IUnknown);
            impl IDWriteFontFace {
                pub unsafe fn GetMetrics(&self, fontfacemetrics: *mut DWRITE_FONT_METRICS) {
                    unsafe {
                        (windows_core::Interface::vtable(self).GetMetrics)(windows_core::Interface::as_raw(self), fontfacemetrics as _);
                    }
                }
            }
            unsafe impl Send for IDWriteFontFace {}
            unsafe impl Sync for IDWriteFontFace {}
            impl windows_core::RuntimeName for IDWriteFontFace {}
            windows_core::imp::define_interface!(IDWriteFontFace1, IDWriteFontFace1_Vtbl, 0xa71efdb4_9fdb_4838_ad90_cfc3be8c3daf);
            impl core::ops::Deref for IDWriteFontFace1 {
                type Target = IDWriteFontFace;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            windows_core::imp::interface_hierarchy!(IDWriteFontFace1, windows_core::IUnknown, IDWriteFontFace);
            impl IDWriteFontFace1 {
                pub unsafe fn GetMetrics(&self, fontmetrics: *mut DWRITE_FONT_METRICS1) {
                    unsafe {
                        (windows_core::Interface::vtable(self).GetMetrics)(windows_core::Interface::as_raw(self), fontmetrics as _);
                    }
                }
            }
            unsafe impl Send for IDWriteFontFace1 {}
            unsafe impl Sync for IDWriteFontFace1 {}
            impl windows_core::RuntimeName for IDWriteFontFace1 {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IDWriteFontFace1_Vtbl {
                pub base__: IDWriteFontFace_Vtbl,
                pub GetMetrics: unsafe extern "system" fn(*mut core::ffi::c_void, *mut DWRITE_FONT_METRICS1),
                GetGdiCompatibleMetrics: usize,
                GetCaretMetrics: usize,
                GetUnicodeRanges: usize,
                IsMonospacedFont: usize,
                GetDesignGlyphAdvances: usize,
                GetGdiCompatibleGlyphAdvances: usize,
                GetKerningPairAdjustments: usize,
                HasKerningPairs: usize,
                GetRecommendedRenderingMode: usize,
                GetVerticalGlyphVariants: usize,
                HasVerticalGlyphVariants: usize,
            }
            windows_core::imp::define_interface!(IDWriteFontFace2, IDWriteFontFace2_Vtbl, 0xd8b768ff_64bc_4e66_982b_ec8e87f693f7);
            impl core::ops::Deref for IDWriteFontFace2 {
                type Target = IDWriteFontFace1;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            windows_core::imp::interface_hierarchy!(IDWriteFontFace2, windows_core::IUnknown, IDWriteFontFace, IDWriteFontFace1);
            impl IDWriteFontFace2 {
                pub unsafe fn IsColorFont(&self) -> windows_core::BOOL {
                    unsafe { (windows_core::Interface::vtable(self).IsColorFont)(windows_core::Interface::as_raw(self)) }
                }
            }
            unsafe impl Send for IDWriteFontFace2 {}
            unsafe impl Sync for IDWriteFontFace2 {}
            impl windows_core::RuntimeName for IDWriteFontFace2 {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IDWriteFontFace2_Vtbl {
                pub base__: IDWriteFontFace1_Vtbl,
                pub IsColorFont: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::BOOL,
                GetColorPaletteCount: usize,
                GetPaletteEntryCount: usize,
                GetPaletteEntries: usize,
                GetRecommendedRenderingMode: usize,
            }
            #[repr(C)]
            #[doc(hidden)]
            pub struct IDWriteFontFace_Vtbl {
                pub base__: windows_core::IUnknown_Vtbl,
                GetType: usize,
                GetFiles: usize,
                GetIndex: usize,
                GetSimulations: usize,
                IsSymbolFont: usize,
                pub GetMetrics: unsafe extern "system" fn(*mut core::ffi::c_void, *mut DWRITE_FONT_METRICS),
                GetGlyphCount: usize,
                GetDesignGlyphMetrics: usize,
                GetGlyphIndices: usize,
                TryGetFontTable: usize,
                ReleaseFontTable: usize,
                GetGlyphRunOutline: usize,
                GetRecommendedRenderingMode: usize,
                GetGdiCompatibleMetrics: usize,
                GetGdiCompatibleGlyphMetrics: usize,
            }
            windows_core::imp::define_interface!(IDWriteGlyphRunAnalysis, IDWriteGlyphRunAnalysis_Vtbl, 0x7d97dbf7_e085_42d4_81e3_6a883bded118);
            windows_core::imp::interface_hierarchy!(IDWriteGlyphRunAnalysis, windows_core::IUnknown);
            impl IDWriteGlyphRunAnalysis {
                pub unsafe fn GetAlphaTextureBounds(&self, texturetype: DWRITE_TEXTURE_TYPE) -> windows_core::Result<super::super::Foundation::RECT> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GetAlphaTextureBounds)(windows_core::Interface::as_raw(self), texturetype, &mut result__).map(|| result__)
                    }
                }
                pub unsafe fn CreateAlphaTexture(&self, texturetype: DWRITE_TEXTURE_TYPE, texturebounds: *const super::super::Foundation::RECT, alphavalues: &mut [u8]) -> windows_core::Result<()> {
                    unsafe { (windows_core::Interface::vtable(self).CreateAlphaTexture)(windows_core::Interface::as_raw(self), texturetype, texturebounds, core::mem::transmute(alphavalues.as_mut_ptr()), alphavalues.len().try_into().unwrap()).ok() }
                }
            }
            unsafe impl Send for IDWriteGlyphRunAnalysis {}
            unsafe impl Sync for IDWriteGlyphRunAnalysis {}
            impl windows_core::RuntimeName for IDWriteGlyphRunAnalysis {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IDWriteGlyphRunAnalysis_Vtbl {
                pub base__: windows_core::IUnknown_Vtbl,
                pub GetAlphaTextureBounds: unsafe extern "system" fn(*mut core::ffi::c_void, DWRITE_TEXTURE_TYPE, *mut super::super::Foundation::RECT) -> windows_core::HRESULT,
                pub CreateAlphaTexture: unsafe extern "system" fn(*mut core::ffi::c_void, DWRITE_TEXTURE_TYPE, *const super::super::Foundation::RECT, *mut u8, u32) -> windows_core::HRESULT,
                GetAlphaBlendParams: usize,
            }
            windows_core::imp::define_interface!(IDWriteInlineObject, IDWriteInlineObject_Vtbl, 0x8339fde3_106f_47ab_8373_1c6295eb10b3);
            windows_core::imp::interface_hierarchy!(IDWriteInlineObject, windows_core::IUnknown);
            impl IDWriteInlineObject {
                pub unsafe fn Draw<P1, P6>(&self, clientdrawingcontext: Option<*const core::ffi::c_void>, renderer: P1, originx: f32, originy: f32, issideways: bool, isrighttoleft: bool, clientdrawingeffect: P6) -> windows_core::Result<()>
                where
                    P1: windows_core::Param<IDWriteTextRenderer>,
                    P6: windows_core::Param<windows_core::IUnknown>,
                {
                    unsafe { (windows_core::Interface::vtable(self).Draw)(windows_core::Interface::as_raw(self), clientdrawingcontext.unwrap_or(core::mem::zeroed()) as _, renderer.param().abi(), originx, originy, issideways.into(), isrighttoleft.into(), clientdrawingeffect.param().abi()).ok() }
                }
                pub unsafe fn GetMetrics(&self) -> windows_core::Result<DWRITE_INLINE_OBJECT_METRICS> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GetMetrics)(windows_core::Interface::as_raw(self), &mut result__).map(|| result__)
                    }
                }
            }
            unsafe impl Send for IDWriteInlineObject {}
            unsafe impl Sync for IDWriteInlineObject {}
            impl windows_core::RuntimeName for IDWriteInlineObject {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IDWriteInlineObject_Vtbl {
                pub base__: windows_core::IUnknown_Vtbl,
                pub Draw: unsafe extern "system" fn(*mut core::ffi::c_void, *const core::ffi::c_void, *mut core::ffi::c_void, f32, f32, windows_core::BOOL, windows_core::BOOL, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub GetMetrics: unsafe extern "system" fn(*mut core::ffi::c_void, *mut DWRITE_INLINE_OBJECT_METRICS) -> windows_core::HRESULT,
                GetOverhangMetrics: usize,
                GetBreakConditions: usize,
            }
            windows_core::imp::define_interface!(IDWritePixelSnapping, IDWritePixelSnapping_Vtbl, 0xeaf3a2da_ecf4_4d24_b644_b34f6842024b);
            windows_core::imp::interface_hierarchy!(IDWritePixelSnapping, windows_core::IUnknown);
            impl IDWritePixelSnapping {
            }
            unsafe impl Send for IDWritePixelSnapping {}
            unsafe impl Sync for IDWritePixelSnapping {}
            impl windows_core::RuntimeName for IDWritePixelSnapping {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IDWritePixelSnapping_Vtbl {
                pub base__: windows_core::IUnknown_Vtbl,
                IsPixelSnappingDisabled: usize,
                GetCurrentTransform: usize,
                GetPixelsPerDip: usize,
            }
            windows_core::imp::define_interface!(IDWriteTextFormat, IDWriteTextFormat_Vtbl, 0x9c906818_31d7_4fd3_a151_7c5e225db55a);
            windows_core::imp::interface_hierarchy!(IDWriteTextFormat, windows_core::IUnknown);
            impl IDWriteTextFormat {
                pub unsafe fn SetWordWrapping(&self, wordwrapping: DWRITE_WORD_WRAPPING) -> windows_core::Result<()> {
                    unsafe { (windows_core::Interface::vtable(self).SetWordWrapping)(windows_core::Interface::as_raw(self), wordwrapping).ok() }
                }
                pub unsafe fn SetReadingDirection(&self, readingdirection: DWRITE_READING_DIRECTION) -> windows_core::Result<()> {
                    unsafe { (windows_core::Interface::vtable(self).SetReadingDirection)(windows_core::Interface::as_raw(self), readingdirection).ok() }
                }
                pub unsafe fn SetTrimming<P1>(&self, trimmingoptions: *const DWRITE_TRIMMING, trimmingsign: P1) -> windows_core::Result<()>
                where
                    P1: windows_core::Param<IDWriteInlineObject>,
                {
                    unsafe { (windows_core::Interface::vtable(self).SetTrimming)(windows_core::Interface::as_raw(self), trimmingoptions, trimmingsign.param().abi()).ok() }
                }
                pub unsafe fn SetLineSpacing(&self, linespacingmethod: DWRITE_LINE_SPACING_METHOD, linespacing: f32, baseline: f32) -> windows_core::Result<()> {
                    unsafe { (windows_core::Interface::vtable(self).SetLineSpacing)(windows_core::Interface::as_raw(self), linespacingmethod, linespacing, baseline).ok() }
                }
            }
            unsafe impl Send for IDWriteTextFormat {}
            unsafe impl Sync for IDWriteTextFormat {}
            impl windows_core::RuntimeName for IDWriteTextFormat {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IDWriteTextFormat_Vtbl {
                pub base__: windows_core::IUnknown_Vtbl,
                SetTextAlignment: usize,
                SetParagraphAlignment: usize,
                pub SetWordWrapping: unsafe extern "system" fn(*mut core::ffi::c_void, DWRITE_WORD_WRAPPING) -> windows_core::HRESULT,
                pub SetReadingDirection: unsafe extern "system" fn(*mut core::ffi::c_void, DWRITE_READING_DIRECTION) -> windows_core::HRESULT,
                SetFlowDirection: usize,
                SetIncrementalTabStop: usize,
                pub SetTrimming: unsafe extern "system" fn(*mut core::ffi::c_void, *const DWRITE_TRIMMING, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub SetLineSpacing: unsafe extern "system" fn(*mut core::ffi::c_void, DWRITE_LINE_SPACING_METHOD, f32, f32) -> windows_core::HRESULT,
                GetTextAlignment: usize,
                GetParagraphAlignment: usize,
                GetWordWrapping: usize,
                GetReadingDirection: usize,
                GetFlowDirection: usize,
                GetIncrementalTabStop: usize,
                GetTrimming: usize,
                GetLineSpacing: usize,
                GetFontCollection: usize,
                GetFontFamilyNameLength: usize,
                GetFontFamilyName: usize,
                GetFontWeight: usize,
                GetFontStyle: usize,
                GetFontStretch: usize,
                GetFontSize: usize,
                GetLocaleNameLength: usize,
                GetLocaleName: usize,
            }
            windows_core::imp::define_interface!(IDWriteTextLayout, IDWriteTextLayout_Vtbl, 0x53737037_6d14_410b_9bfe_0b182bb70961);
            impl core::ops::Deref for IDWriteTextLayout {
                type Target = IDWriteTextFormat;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            windows_core::imp::interface_hierarchy!(IDWriteTextLayout, windows_core::IUnknown, IDWriteTextFormat);
            impl IDWriteTextLayout {
                pub unsafe fn SetFontSize(&self, fontsize: f32, textrange: DWRITE_TEXT_RANGE) -> windows_core::Result<()> {
                    unsafe { (windows_core::Interface::vtable(self).SetFontSize)(windows_core::Interface::as_raw(self), fontsize, textrange).ok() }
                }
                pub unsafe fn Draw<P1>(&self, clientdrawingcontext: Option<*const core::ffi::c_void>, renderer: P1, originx: f32, originy: f32) -> windows_core::Result<()>
                where
                    P1: windows_core::Param<IDWriteTextRenderer>,
                {
                    unsafe { (windows_core::Interface::vtable(self).Draw)(windows_core::Interface::as_raw(self), clientdrawingcontext.unwrap_or(core::mem::zeroed()) as _, renderer.param().abi(), originx, originy).ok() }
                }
                pub unsafe fn GetMetrics(&self, textmetrics: *mut DWRITE_TEXT_METRICS) -> windows_core::Result<()> {
                    unsafe { (windows_core::Interface::vtable(self).GetMetrics)(windows_core::Interface::as_raw(self), textmetrics as _).ok() }
                }
                pub unsafe fn GetClusterMetrics(&self, mut clustermetrics: Option<&mut [DWRITE_CLUSTER_METRICS]>, actualclustercount: *mut u32) -> windows_core::Result<()> {
                    unsafe { (windows_core::Interface::vtable(self).GetClusterMetrics)(windows_core::Interface::as_raw(self), core::mem::transmute(clustermetrics.as_deref_mut().map_or(core::ptr::null_mut(), |slice| slice.as_mut_ptr())), clustermetrics.as_deref().map_or(0, |slice| slice.len().try_into().unwrap()), actualclustercount as _).ok() }
                }
                pub unsafe fn HitTestPoint(&self, pointx: f32, pointy: f32, istrailinghit: *mut windows_core::BOOL, isinside: *mut windows_core::BOOL, hittestmetrics: *mut DWRITE_HIT_TEST_METRICS) -> windows_core::Result<()> {
                    unsafe { (windows_core::Interface::vtable(self).HitTestPoint)(windows_core::Interface::as_raw(self), pointx, pointy, istrailinghit as _, isinside as _, hittestmetrics as _).ok() }
                }
                pub unsafe fn HitTestTextPosition(&self, textposition: u32, istrailinghit: bool, pointx: *mut f32, pointy: *mut f32, hittestmetrics: *mut DWRITE_HIT_TEST_METRICS) -> windows_core::Result<()> {
                    unsafe { (windows_core::Interface::vtable(self).HitTestTextPosition)(windows_core::Interface::as_raw(self), textposition, istrailinghit.into(), pointx as _, pointy as _, hittestmetrics as _).ok() }
                }
                pub unsafe fn HitTestTextRange(&self, textposition: u32, textlength: u32, originx: f32, originy: f32, mut hittestmetrics: Option<&mut [DWRITE_HIT_TEST_METRICS]>, actualhittestmetricscount: *mut u32) -> windows_core::Result<()> {
                    unsafe { (windows_core::Interface::vtable(self).HitTestTextRange)(windows_core::Interface::as_raw(self), textposition, textlength, originx, originy, core::mem::transmute(hittestmetrics.as_deref_mut().map_or(core::ptr::null_mut(), |slice| slice.as_mut_ptr())), hittestmetrics.as_deref().map_or(0, |slice| slice.len().try_into().unwrap()), actualhittestmetricscount as _).ok() }
                }
            }
            unsafe impl Send for IDWriteTextLayout {}
            unsafe impl Sync for IDWriteTextLayout {}
            impl windows_core::RuntimeName for IDWriteTextLayout {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IDWriteTextLayout_Vtbl {
                pub base__: IDWriteTextFormat_Vtbl,
                SetMaxWidth: usize,
                SetMaxHeight: usize,
                SetFontCollection: usize,
                SetFontFamilyName: usize,
                SetFontWeight: usize,
                SetFontStyle: usize,
                SetFontStretch: usize,
                pub SetFontSize: unsafe extern "system" fn(*mut core::ffi::c_void, f32, DWRITE_TEXT_RANGE) -> windows_core::HRESULT,
                SetUnderline: usize,
                SetStrikethrough: usize,
                SetDrawingEffect: usize,
                SetInlineObject: usize,
                SetTypography: usize,
                SetLocaleName: usize,
                GetMaxWidth: usize,
                GetMaxHeight: usize,
                GetFontCollection: usize,
                GetFontFamilyNameLength: usize,
                GetFontFamilyName: usize,
                GetFontWeight: usize,
                GetFontStyle: usize,
                GetFontStretch: usize,
                GetFontSize: usize,
                GetUnderline: usize,
                GetStrikethrough: usize,
                GetDrawingEffect: usize,
                GetInlineObject: usize,
                GetTypography: usize,
                GetLocaleNameLength: usize,
                GetLocaleName: usize,
                pub Draw: unsafe extern "system" fn(*mut core::ffi::c_void, *const core::ffi::c_void, *mut core::ffi::c_void, f32, f32) -> windows_core::HRESULT,
                GetLineMetrics: usize,
                pub GetMetrics: unsafe extern "system" fn(*mut core::ffi::c_void, *mut DWRITE_TEXT_METRICS) -> windows_core::HRESULT,
                GetOverhangMetrics: usize,
                pub GetClusterMetrics: unsafe extern "system" fn(*mut core::ffi::c_void, *mut DWRITE_CLUSTER_METRICS, u32, *mut u32) -> windows_core::HRESULT,
                DetermineMinWidth: usize,
                pub HitTestPoint: unsafe extern "system" fn(*mut core::ffi::c_void, f32, f32, *mut windows_core::BOOL, *mut windows_core::BOOL, *mut DWRITE_HIT_TEST_METRICS) -> windows_core::HRESULT,
                pub HitTestTextPosition: unsafe extern "system" fn(*mut core::ffi::c_void, u32, windows_core::BOOL, *mut f32, *mut f32, *mut DWRITE_HIT_TEST_METRICS) -> windows_core::HRESULT,
                pub HitTestTextRange: unsafe extern "system" fn(*mut core::ffi::c_void, u32, u32, f32, f32, *mut DWRITE_HIT_TEST_METRICS, u32, *mut u32) -> windows_core::HRESULT,
            }
            windows_core::imp::define_interface!(IDWriteTextRenderer, IDWriteTextRenderer_Vtbl, 0xef8a8135_5cc6_45fe_8825_c5a0724eb819);
            impl core::ops::Deref for IDWriteTextRenderer {
                type Target = IDWritePixelSnapping;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            windows_core::imp::interface_hierarchy!(IDWriteTextRenderer, windows_core::IUnknown, IDWritePixelSnapping);
            impl IDWriteTextRenderer {
            }
            unsafe impl Send for IDWriteTextRenderer {}
            unsafe impl Sync for IDWriteTextRenderer {}
            impl windows_core::RuntimeName for IDWriteTextRenderer {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IDWriteTextRenderer_Vtbl {
                pub base__: IDWritePixelSnapping_Vtbl,
                DrawGlyphRun: usize,
                DrawUnderline: usize,
                DrawStrikethrough: usize,
                DrawInlineObject: usize,
            }
        }
        pub mod Dwm {
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DWMWINDOWATTRIBUTE(pub i32);
            #[repr(C, packed(1))]
            #[derive(Clone, Copy, Default)]
            pub struct DWM_TIMING_INFO {
                pub cbSize: u32,
                pub rateRefresh: UNSIGNED_RATIO,
                pub qpcRefreshPeriod: u64,
                pub rateCompose: UNSIGNED_RATIO,
                pub qpcVBlank: u64,
                pub cRefresh: u64,
                pub cDXRefresh: u32,
                pub qpcCompose: u64,
                pub cFrame: u64,
                pub cDXPresent: u32,
                pub cRefreshFrame: u64,
                pub cFrameSubmitted: u64,
                pub cDXPresentSubmitted: u32,
                pub cFrameConfirmed: u64,
                pub cDXPresentConfirmed: u32,
                pub cRefreshConfirmed: u64,
                pub cDXRefreshConfirmed: u32,
                pub cFramesLate: u64,
                pub cFramesOutstanding: u32,
                pub cFrameDisplayed: u64,
                pub qpcFrameDisplayed: u64,
                pub cRefreshFrameDisplayed: u64,
                pub cFrameComplete: u64,
                pub qpcFrameComplete: u64,
                pub cFramePending: u64,
                pub qpcFramePending: u64,
                pub cFramesDisplayed: u64,
                pub cFramesComplete: u64,
                pub cFramesPending: u64,
                pub cFramesAvailable: u64,
                pub cFramesDropped: u64,
                pub cFramesMissed: u64,
                pub cRefreshNextDisplayed: u64,
                pub cRefreshNextPresented: u64,
                pub cRefreshesDisplayed: u64,
                pub cRefreshesPresented: u64,
                pub cRefreshStarted: u64,
                pub cPixelsReceived: u64,
                pub cPixelsDrawn: u64,
                pub cBuffersEmpty: u64,
            }
            #[inline]
            pub unsafe fn DwmExtendFrameIntoClientArea(hwnd: super::super::Foundation::HWND, pmarinset: *const super::super::UI::Controls::MARGINS) -> windows_core::Result<()> {
                windows_core::link!("dwmapi.dll" "system" fn DwmExtendFrameIntoClientArea(hwnd : super::super::Foundation::HWND, pmarinset : *const super::super::UI::Controls::MARGINS) -> windows_core::HRESULT);
                unsafe { DwmExtendFrameIntoClientArea(hwnd, pmarinset).ok() }
            }
            #[inline]
            pub unsafe fn DwmFlush() -> windows_core::Result<()> {
                windows_core::link!("dwmapi.dll" "system" fn DwmFlush() -> windows_core::HRESULT);
                unsafe { DwmFlush().ok() }
            }
            #[inline]
            pub unsafe fn DwmGetCompositionTimingInfo(hwnd: super::super::Foundation::HWND, ptiminginfo: *mut DWM_TIMING_INFO) -> windows_core::Result<()> {
                windows_core::link!("dwmapi.dll" "system" fn DwmGetCompositionTimingInfo(hwnd : super::super::Foundation::HWND, ptiminginfo : *mut DWM_TIMING_INFO) -> windows_core::HRESULT);
                unsafe { DwmGetCompositionTimingInfo(hwnd, ptiminginfo as _).ok() }
            }
            #[inline]
            pub unsafe fn DwmGetWindowAttribute(hwnd: super::super::Foundation::HWND, dwattribute: DWMWINDOWATTRIBUTE, pvattribute: *mut core::ffi::c_void, cbattribute: u32) -> windows_core::Result<()> {
                windows_core::link!("dwmapi.dll" "system" fn DwmGetWindowAttribute(hwnd : super::super::Foundation::HWND, dwattribute : u32, pvattribute : *mut core::ffi::c_void, cbattribute : u32) -> windows_core::HRESULT);
                unsafe { DwmGetWindowAttribute(hwnd, dwattribute.0 as _, pvattribute as _, cbattribute).ok() }
            }
            #[inline]
            pub unsafe fn DwmSetWindowAttribute(hwnd: super::super::Foundation::HWND, dwattribute: DWMWINDOWATTRIBUTE, pvattribute: *const core::ffi::c_void, cbattribute: u32) -> windows_core::Result<()> {
                windows_core::link!("dwmapi.dll" "system" fn DwmSetWindowAttribute(hwnd : super::super::Foundation::HWND, dwattribute : u32, pvattribute : *const core::ffi::c_void, cbattribute : u32) -> windows_core::HRESULT);
                unsafe { DwmSetWindowAttribute(hwnd, dwattribute.0 as _, pvattribute, cbattribute).ok() }
            }
            #[repr(C, packed(1))]
            #[derive(Clone, Copy, Default)]
            pub struct UNSIGNED_RATIO {
                pub uiNumerator: u32,
                pub uiDenominator: u32,
            }
        }
        pub mod Gdi {
            #[inline]
            pub unsafe fn AlphaBlend(hdcdest: HDC, xorigindest: i32, yorigindest: i32, wdest: i32, hdest: i32, hdcsrc: HDC, xoriginsrc: i32, yoriginsrc: i32, wsrc: i32, hsrc: i32, ftn: BLENDFUNCTION) -> windows_core::BOOL {
                windows_core::link!("msimg32.dll" "system" fn AlphaBlend(hdcdest : HDC, xorigindest : i32, yorigindest : i32, wdest : i32, hdest : i32, hdcsrc : HDC, xoriginsrc : i32, yoriginsrc : i32, wsrc : i32, hsrc : i32, ftn : BLENDFUNCTION) -> windows_core::BOOL);
                unsafe { AlphaBlend(hdcdest, xorigindest, yorigindest, wdest, hdest, hdcsrc, xoriginsrc, yoriginsrc, wsrc, hsrc, ftn) }
            }
            #[inline]
            pub unsafe fn Arc(hdc: HDC, x1: i32, y1: i32, x2: i32, y2: i32, x3: i32, y3: i32, x4: i32, y4: i32) -> windows_core::BOOL {
                windows_core::link!("gdi32.dll" "system" fn Arc(hdc : HDC, x1 : i32, y1 : i32, x2 : i32, y2 : i32, x3 : i32, y3 : i32, x4 : i32, y4 : i32) -> windows_core::BOOL);
                unsafe { Arc(hdc, x1, y1, x2, y2, x3, y3, x4, y4) }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct BACKGROUND_MODE(pub u32);
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Eq, PartialEq)]
            pub struct BITMAPINFO {
                pub bmiHeader: BITMAPINFOHEADER,
                pub bmiColors: [RGBQUAD; 1],
            }
            impl Default for BITMAPINFO {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct BITMAPINFOHEADER {
                pub biSize: u32,
                pub biWidth: i32,
                pub biHeight: i32,
                pub biPlanes: u16,
                pub biBitCount: u16,
                pub biCompression: u32,
                pub biSizeImage: u32,
                pub biXPelsPerMeter: i32,
                pub biYPelsPerMeter: i32,
                pub biClrUsed: u32,
                pub biClrImportant: u32,
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct BLENDFUNCTION {
                pub BlendOp: u8,
                pub BlendFlags: u8,
                pub SourceConstantAlpha: u8,
                pub AlphaFormat: u8,
            }
            #[inline]
            pub unsafe fn BeginPaint(hwnd: super::super::Foundation::HWND, lppaint: *mut PAINTSTRUCT) -> HDC {
                windows_core::link!("user32.dll" "system" fn BeginPaint(hwnd : super::super::Foundation::HWND, lppaint : *mut PAINTSTRUCT) -> HDC);
                unsafe { BeginPaint(hwnd, lppaint as _) }
            }
            #[inline]
            pub unsafe fn BitBlt(hdc: HDC, x: i32, y: i32, cx: i32, cy: i32, hdcsrc: Option<HDC>, x1: i32, y1: i32, rop: ROP_CODE) -> windows_core::Result<()> {
                windows_core::link!("gdi32.dll" "system" fn BitBlt(hdc : HDC, x : i32, y : i32, cx : i32, cy : i32, hdcsrc : HDC, x1 : i32, y1 : i32, rop : ROP_CODE) -> windows_core::BOOL);
                unsafe { BitBlt(hdc, x, y, cx, cy, hdcsrc.unwrap_or(core::mem::zeroed()) as _, x1, y1, rop).ok() }
            }
            pub const CAPTUREBLT: ROP_CODE = ROP_CODE(1073741824);
            pub const CLEARTYPE_QUALITY: FONT_QUALITY = FONT_QUALITY(5);
            pub const CLIP_DEFAULT_PRECIS: FONT_CLIP_PRECISION = FONT_CLIP_PRECISION(0);
            pub const COLORONCOLOR: STRETCH_BLT_MODE = STRETCH_BLT_MODE(3);
            pub const COLOR_BTNFACE: SYS_COLOR_INDEX = SYS_COLOR_INDEX(15);
            pub const COLOR_GRAYTEXT: SYS_COLOR_INDEX = SYS_COLOR_INDEX(17);
            pub const COLOR_HIGHLIGHT: SYS_COLOR_INDEX = SYS_COLOR_INDEX(13);
            pub const COLOR_HIGHLIGHTTEXT: SYS_COLOR_INDEX = SYS_COLOR_INDEX(14);
            pub const COLOR_HOTLIGHT: SYS_COLOR_INDEX = SYS_COLOR_INDEX(26);
            pub const COLOR_WINDOW: SYS_COLOR_INDEX = SYS_COLOR_INDEX(5);
            pub const COLOR_WINDOWTEXT: SYS_COLOR_INDEX = SYS_COLOR_INDEX(8);
            #[inline]
            pub unsafe fn ClientToScreen(hwnd: super::super::Foundation::HWND, lppoint: *mut super::super::Foundation::POINT) -> windows_core::BOOL {
                windows_core::link!("user32.dll" "system" fn ClientToScreen(hwnd : super::super::Foundation::HWND, lppoint : *mut super::super::Foundation::POINT) -> windows_core::BOOL);
                unsafe { ClientToScreen(hwnd, lppoint as _) }
            }
            #[inline]
            pub unsafe fn CombineRgn(hrgndst: Option<HRGN>, hrgnsrc1: Option<HRGN>, hrgnsrc2: Option<HRGN>, imode: RGN_COMBINE_MODE) -> GDI_REGION_TYPE {
                windows_core::link!("gdi32.dll" "system" fn CombineRgn(hrgndst : HRGN, hrgnsrc1 : HRGN, hrgnsrc2 : HRGN, imode : RGN_COMBINE_MODE) -> GDI_REGION_TYPE);
                unsafe { CombineRgn(hrgndst.unwrap_or(core::mem::zeroed()) as _, hrgnsrc1.unwrap_or(core::mem::zeroed()) as _, hrgnsrc2.unwrap_or(core::mem::zeroed()) as _, imode) }
            }
            #[inline]
            pub unsafe fn CreateCompatibleBitmap(hdc: HDC, cx: i32, cy: i32) -> HBITMAP {
                windows_core::link!("gdi32.dll" "system" fn CreateCompatibleBitmap(hdc : HDC, cx : i32, cy : i32) -> HBITMAP);
                unsafe { CreateCompatibleBitmap(hdc, cx, cy) }
            }
            #[inline]
            pub unsafe fn CreateCompatibleDC(hdc: Option<HDC>) -> HDC {
                windows_core::link!("gdi32.dll" "system" fn CreateCompatibleDC(hdc : HDC) -> HDC);
                unsafe { CreateCompatibleDC(hdc.unwrap_or(core::mem::zeroed()) as _) }
            }
            #[inline]
            pub unsafe fn CreateDIBSection(hdc: Option<HDC>, pbmi: *const BITMAPINFO, usage: DIB_USAGE, ppvbits: *mut *mut core::ffi::c_void, hsection: Option<super::super::Foundation::HANDLE>, offset: u32) -> windows_core::Result<HBITMAP> {
                windows_core::link!("gdi32.dll" "system" fn CreateDIBSection(hdc : HDC, pbmi : *const BITMAPINFO, usage : DIB_USAGE, ppvbits : *mut *mut core::ffi::c_void, hsection : super::super::Foundation::HANDLE, offset : u32) -> HBITMAP);
                let result__ = unsafe { CreateDIBSection(hdc.unwrap_or(core::mem::zeroed()) as _, pbmi, usage, ppvbits as _, hsection.unwrap_or(core::mem::zeroed()) as _, offset) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
            #[inline]
            pub unsafe fn CreateFontW<P13>(cheight: i32, cwidth: i32, cescapement: i32, corientation: i32, cweight: i32, bitalic: u32, bunderline: u32, bstrikeout: u32, icharset: FONT_CHARSET, ioutprecision: FONT_OUTPUT_PRECISION, iclipprecision: FONT_CLIP_PRECISION, iquality: FONT_QUALITY, ipitchandfamily: u32, pszfacename: P13) -> HFONT
            where
                P13: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("gdi32.dll" "system" fn CreateFontW(cheight : i32, cwidth : i32, cescapement : i32, corientation : i32, cweight : i32, bitalic : u32, bunderline : u32, bstrikeout : u32, icharset : u32, ioutprecision : u32, iclipprecision : u32, iquality : u32, ipitchandfamily : u32, pszfacename : windows_core::PCWSTR) -> HFONT);
                unsafe { CreateFontW(cheight, cwidth, cescapement, corientation, cweight, bitalic, bunderline, bstrikeout, icharset.0 as _, ioutprecision.0 as _, iclipprecision.0 as _, iquality.0 as _, ipitchandfamily, pszfacename.param().abi()) }
            }
            #[inline]
            pub unsafe fn CreateRectRgn(x1: i32, y1: i32, x2: i32, y2: i32) -> HRGN {
                windows_core::link!("gdi32.dll" "system" fn CreateRectRgn(x1 : i32, y1 : i32, x2 : i32, y2 : i32) -> HRGN);
                unsafe { CreateRectRgn(x1, y1, x2, y2) }
            }
            #[inline]
            pub unsafe fn CreateRectRgnIndirect(lprect: *const super::super::Foundation::RECT) -> HRGN {
                windows_core::link!("gdi32.dll" "system" fn CreateRectRgnIndirect(lprect : *const super::super::Foundation::RECT) -> HRGN);
                unsafe { CreateRectRgnIndirect(lprect) }
            }
            pub const DC_BRUSH: GET_STOCK_OBJECT_FLAGS = GET_STOCK_OBJECT_FLAGS(18);
            pub const DEFAULT_CHARSET: FONT_CHARSET = FONT_CHARSET(1);
            pub const DIB_RGB_COLORS: DIB_USAGE = DIB_USAGE(0);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DIB_USAGE(pub u32);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DRAW_TEXT_FORMAT(pub u32);
            impl DRAW_TEXT_FORMAT {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for DRAW_TEXT_FORMAT {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for DRAW_TEXT_FORMAT {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for DRAW_TEXT_FORMAT {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for DRAW_TEXT_FORMAT {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for DRAW_TEXT_FORMAT {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            pub const DT_CALCRECT: DRAW_TEXT_FORMAT = DRAW_TEXT_FORMAT(1024);
            pub const DT_CENTER: DRAW_TEXT_FORMAT = DRAW_TEXT_FORMAT(1);
            pub const DT_NOPREFIX: DRAW_TEXT_FORMAT = DRAW_TEXT_FORMAT(2048);
            pub const DT_SINGLELINE: DRAW_TEXT_FORMAT = DRAW_TEXT_FORMAT(32);
            pub const DT_VCENTER: DRAW_TEXT_FORMAT = DRAW_TEXT_FORMAT(4);
            #[inline]
            pub unsafe fn DeleteDC(hdc: HDC) -> windows_core::BOOL {
                windows_core::link!("gdi32.dll" "system" fn DeleteDC(hdc : HDC) -> windows_core::BOOL);
                unsafe { DeleteDC(hdc) }
            }
            #[inline]
            pub unsafe fn DeleteObject(ho: HGDIOBJ) -> windows_core::BOOL {
                windows_core::link!("gdi32.dll" "system" fn DeleteObject(ho : HGDIOBJ) -> windows_core::BOOL);
                unsafe { DeleteObject(ho) }
            }
            #[inline]
            pub unsafe fn DrawTextW(hdc: HDC, lpchtext: &mut [u16], lprc: *mut super::super::Foundation::RECT, format: DRAW_TEXT_FORMAT) -> i32 {
                windows_core::link!("user32.dll" "system" fn DrawTextW(hdc : HDC, lpchtext : windows_core::PCWSTR, cchtext : i32, lprc : *mut super::super::Foundation::RECT, format : DRAW_TEXT_FORMAT) -> i32);
                unsafe { DrawTextW(hdc, core::mem::transmute(lpchtext.as_mut_ptr()), lpchtext.len().try_into().unwrap(), lprc as _, format) }
            }
            #[inline]
            pub unsafe fn EndPaint(hwnd: super::super::Foundation::HWND, lppaint: *const PAINTSTRUCT) -> windows_core::BOOL {
                windows_core::link!("user32.dll" "system" fn EndPaint(hwnd : super::super::Foundation::HWND, lppaint : *const PAINTSTRUCT) -> windows_core::BOOL);
                unsafe { EndPaint(hwnd, lppaint) }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct FONT_CHARSET(pub u8);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct FONT_CLIP_PRECISION(pub u8);
            impl FONT_CLIP_PRECISION {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for FONT_CLIP_PRECISION {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for FONT_CLIP_PRECISION {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for FONT_CLIP_PRECISION {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for FONT_CLIP_PRECISION {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for FONT_CLIP_PRECISION {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct FONT_OUTPUT_PRECISION(pub u8);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct FONT_QUALITY(pub u8);
            #[inline]
            pub unsafe fn FillRect(hdc: HDC, lprc: *const super::super::Foundation::RECT, hbr: HBRUSH) -> i32 {
                windows_core::link!("user32.dll" "system" fn FillRect(hdc : HDC, lprc : *const super::super::Foundation::RECT, hbr : HBRUSH) -> i32);
                unsafe { FillRect(hdc, lprc, hbr) }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct GDI_REGION_TYPE(pub i32);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct GET_STOCK_OBJECT_FLAGS(pub i32);
            #[inline]
            pub unsafe fn GdiFlush() -> windows_core::BOOL {
                windows_core::link!("gdi32.dll" "system" fn GdiFlush() -> windows_core::BOOL);
                unsafe { GdiFlush() }
            }
            #[inline]
            pub unsafe fn GetClipRgn(hdc: HDC, hrgn: HRGN) -> i32 {
                windows_core::link!("gdi32.dll" "system" fn GetClipRgn(hdc : HDC, hrgn : HRGN) -> i32);
                unsafe { GetClipRgn(hdc, hrgn) }
            }
            #[inline]
            pub unsafe fn GetDC(hwnd: Option<super::super::Foundation::HWND>) -> HDC {
                windows_core::link!("user32.dll" "system" fn GetDC(hwnd : super::super::Foundation::HWND) -> HDC);
                unsafe { GetDC(hwnd.unwrap_or(core::mem::zeroed()) as _) }
            }
            #[inline]
            pub unsafe fn GetMonitorInfoW(hmonitor: HMONITOR, lpmi: *mut MONITORINFO) -> windows_core::BOOL {
                windows_core::link!("user32.dll" "system" fn GetMonitorInfoW(hmonitor : HMONITOR, lpmi : *mut MONITORINFO) -> windows_core::BOOL);
                unsafe { GetMonitorInfoW(hmonitor, lpmi as _) }
            }
            #[inline]
            pub unsafe fn GetRegionData(hrgn: HRGN, ncount: u32, lprgndata: Option<*mut RGNDATA>) -> u32 {
                windows_core::link!("gdi32.dll" "system" fn GetRegionData(hrgn : HRGN, ncount : u32, lprgndata : *mut RGNDATA) -> u32);
                unsafe { GetRegionData(hrgn, ncount, lprgndata.unwrap_or(core::mem::zeroed()) as _) }
            }
            #[inline]
            pub unsafe fn GetStockObject(i: GET_STOCK_OBJECT_FLAGS) -> HGDIOBJ {
                windows_core::link!("gdi32.dll" "system" fn GetStockObject(i : GET_STOCK_OBJECT_FLAGS) -> HGDIOBJ);
                unsafe { GetStockObject(i) }
            }
            #[inline]
            pub unsafe fn GetSysColor(nindex: SYS_COLOR_INDEX) -> u32 {
                windows_core::link!("user32.dll" "system" fn GetSysColor(nindex : SYS_COLOR_INDEX) -> u32);
                unsafe { GetSysColor(nindex) }
            }
            #[inline]
            pub unsafe fn GetUpdateRgn(hwnd: super::super::Foundation::HWND, hrgn: HRGN, berase: bool) -> GDI_REGION_TYPE {
                windows_core::link!("user32.dll" "system" fn GetUpdateRgn(hwnd : super::super::Foundation::HWND, hrgn : HRGN, berase : windows_core::BOOL) -> GDI_REGION_TYPE);
                unsafe { GetUpdateRgn(hwnd, hrgn, berase.into()) }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub struct HBITMAP(pub *mut core::ffi::c_void);
            impl Default for HBITMAP {
                fn default() -> Self {
                    Self(core::ptr::null_mut())
                }
            }
            impl HBITMAP {
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1 as _ || self.0 == 0 as _
                }
            }
            impl windows_core::Free for HBITMAP {
                #[inline]
                unsafe fn free(&mut self) {
                    if !self.is_invalid() {
                        windows_core::link!("gdi32.dll" "system" fn DeleteObject(ho : *mut core::ffi::c_void) -> i32);
                        unsafe {
                            DeleteObject(self.0);
                        }
                    }
                }
            }
            impl windows_core::imp::CanInto<HGDIOBJ> for HBITMAP {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub struct HBRUSH(pub *mut core::ffi::c_void);
            impl Default for HBRUSH {
                fn default() -> Self {
                    Self(core::ptr::null_mut())
                }
            }
            impl HBRUSH {
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1 as _ || self.0 == 0 as _
                }
            }
            impl windows_core::Free for HBRUSH {
                #[inline]
                unsafe fn free(&mut self) {
                    if !self.is_invalid() {
                        windows_core::link!("gdi32.dll" "system" fn DeleteObject(ho : *mut core::ffi::c_void) -> i32);
                        unsafe {
                            DeleteObject(self.0);
                        }
                    }
                }
            }
            impl windows_core::imp::CanInto<HGDIOBJ> for HBRUSH {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub struct HDC(pub *mut core::ffi::c_void);
            impl Default for HDC {
                fn default() -> Self {
                    Self(core::ptr::null_mut())
                }
            }
            impl HDC {
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1 as _ || self.0 == 0 as _
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub struct HFONT(pub *mut core::ffi::c_void);
            impl Default for HFONT {
                fn default() -> Self {
                    Self(core::ptr::null_mut())
                }
            }
            impl HFONT {
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1 as _ || self.0 == 0 as _
                }
            }
            impl windows_core::Free for HFONT {
                #[inline]
                unsafe fn free(&mut self) {
                    if !self.is_invalid() {
                        windows_core::link!("gdi32.dll" "system" fn DeleteObject(ho : *mut core::ffi::c_void) -> i32);
                        unsafe {
                            DeleteObject(self.0);
                        }
                    }
                }
            }
            impl windows_core::imp::CanInto<HGDIOBJ> for HFONT {}
            impl From<HBITMAP> for HGDIOBJ {
                fn from(value: HBITMAP) -> Self {
                    Self(value.0)
                }
            }
            impl From<HBRUSH> for HGDIOBJ {
                fn from(value: HBRUSH) -> Self {
                    Self(value.0)
                }
            }
            impl From<HFONT> for HGDIOBJ {
                fn from(value: HFONT) -> Self {
                    Self(value.0)
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub struct HGDIOBJ(pub *mut core::ffi::c_void);
            impl Default for HGDIOBJ {
                fn default() -> Self {
                    Self(core::ptr::null_mut())
                }
            }
            impl HGDIOBJ {
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1 as _ || self.0 == 0 as _
                }
            }
            impl windows_core::Free for HGDIOBJ {
                #[inline]
                unsafe fn free(&mut self) {
                    if !self.is_invalid() {
                        windows_core::link!("gdi32.dll" "system" fn DeleteObject(ho : *mut core::ffi::c_void) -> i32);
                        unsafe {
                            DeleteObject(self.0);
                        }
                    }
                }
            }
            impl From<HPALETTE> for HGDIOBJ {
                fn from(value: HPALETTE) -> Self {
                    Self(value.0)
                }
            }
            impl From<HPEN> for HGDIOBJ {
                fn from(value: HPEN) -> Self {
                    Self(value.0)
                }
            }
            impl From<HRGN> for HGDIOBJ {
                fn from(value: HRGN) -> Self {
                    Self(value.0)
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub struct HMONITOR(pub *mut core::ffi::c_void);
            impl Default for HMONITOR {
                fn default() -> Self {
                    Self(core::ptr::null_mut())
                }
            }
            impl HMONITOR {
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1 as _ || self.0 == 0 as _
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub struct HPALETTE(pub *mut core::ffi::c_void);
            impl Default for HPALETTE {
                fn default() -> Self {
                    Self(core::ptr::null_mut())
                }
            }
            impl HPALETTE {
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1 as _ || self.0 == 0 as _
                }
            }
            impl windows_core::Free for HPALETTE {
                #[inline]
                unsafe fn free(&mut self) {
                    if !self.is_invalid() {
                        windows_core::link!("gdi32.dll" "system" fn DeleteObject(ho : *mut core::ffi::c_void) -> i32);
                        unsafe {
                            DeleteObject(self.0);
                        }
                    }
                }
            }
            impl windows_core::imp::CanInto<HGDIOBJ> for HPALETTE {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub struct HPEN(pub *mut core::ffi::c_void);
            impl Default for HPEN {
                fn default() -> Self {
                    Self(core::ptr::null_mut())
                }
            }
            impl HPEN {
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1 as _ || self.0 == 0 as _
                }
            }
            impl windows_core::Free for HPEN {
                #[inline]
                unsafe fn free(&mut self) {
                    if !self.is_invalid() {
                        windows_core::link!("gdi32.dll" "system" fn DeleteObject(ho : *mut core::ffi::c_void) -> i32);
                        unsafe {
                            DeleteObject(self.0);
                        }
                    }
                }
            }
            impl windows_core::imp::CanInto<HGDIOBJ> for HPEN {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub struct HRGN(pub *mut core::ffi::c_void);
            impl Default for HRGN {
                fn default() -> Self {
                    Self(core::ptr::null_mut())
                }
            }
            impl HRGN {
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1 as _ || self.0 == 0 as _
                }
            }
            impl windows_core::Free for HRGN {
                #[inline]
                unsafe fn free(&mut self) {
                    if !self.is_invalid() {
                        windows_core::link!("gdi32.dll" "system" fn DeleteObject(ho : *mut core::ffi::c_void) -> i32);
                        unsafe {
                            DeleteObject(self.0);
                        }
                    }
                }
            }
            impl windows_core::imp::CanInto<HGDIOBJ> for HRGN {}
            #[inline]
            pub unsafe fn IntersectClipRect(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> GDI_REGION_TYPE {
                windows_core::link!("gdi32.dll" "system" fn IntersectClipRect(hdc : HDC, left : i32, top : i32, right : i32, bottom : i32) -> GDI_REGION_TYPE);
                unsafe { IntersectClipRect(hdc, left, top, right, bottom) }
            }
            #[inline]
            pub unsafe fn InvalidateRgn(hwnd: super::super::Foundation::HWND, hrgn: Option<HRGN>, berase: bool) -> windows_core::BOOL {
                windows_core::link!("user32.dll" "system" fn InvalidateRgn(hwnd : super::super::Foundation::HWND, hrgn : HRGN, berase : windows_core::BOOL) -> windows_core::BOOL);
                unsafe { InvalidateRgn(hwnd, hrgn.unwrap_or(core::mem::zeroed()) as _, berase.into()) }
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct MONITORINFO {
                pub cbSize: u32,
                pub rcMonitor: super::super::Foundation::RECT,
                pub rcWork: super::super::Foundation::RECT,
                pub dwFlags: u32,
            }
            pub const MONITOR_DEFAULTTONEAREST: MONITOR_FROM_FLAGS = MONITOR_FROM_FLAGS(2);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct MONITOR_FROM_FLAGS(pub u32);
            #[inline]
            pub unsafe fn MonitorFromPoint(pt: super::super::Foundation::POINT, dwflags: MONITOR_FROM_FLAGS) -> HMONITOR {
                windows_core::link!("user32.dll" "system" fn MonitorFromPoint(pt : super::super::Foundation::POINT, dwflags : MONITOR_FROM_FLAGS) -> HMONITOR);
                unsafe { MonitorFromPoint(pt, dwflags) }
            }
            pub const OUT_DEFAULT_PRECIS: FONT_OUTPUT_PRECISION = FONT_OUTPUT_PRECISION(0);
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Eq, PartialEq)]
            pub struct PAINTSTRUCT {
                pub hdc: HDC,
                pub fErase: windows_core::BOOL,
                pub rcPaint: super::super::Foundation::RECT,
                pub fRestore: windows_core::BOOL,
                pub fIncUpdate: windows_core::BOOL,
                pub rgbReserved: [u8; 32],
            }
            impl Default for PAINTSTRUCT {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct RGBQUAD {
                pub rgbBlue: u8,
                pub rgbGreen: u8,
                pub rgbRed: u8,
                pub rgbReserved: u8,
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Eq, PartialEq)]
            pub struct RGNDATA {
                pub rdh: RGNDATAHEADER,
                pub Buffer: [i8; 1],
            }
            impl Default for RGNDATA {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct RGNDATAHEADER {
                pub dwSize: u32,
                pub iType: u32,
                pub nCount: u32,
                pub nRgnSize: u32,
                pub rcBound: super::super::Foundation::RECT,
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct RGN_COMBINE_MODE(pub i32);
            pub const RGN_DIFF: RGN_COMBINE_MODE = RGN_COMBINE_MODE(4);
            pub const RGN_OR: RGN_COMBINE_MODE = RGN_COMBINE_MODE(2);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct ROP_CODE(pub u32);
            impl ROP_CODE {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for ROP_CODE {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for ROP_CODE {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for ROP_CODE {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for ROP_CODE {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for ROP_CODE {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            #[inline]
            pub unsafe fn ReleaseDC(hwnd: Option<super::super::Foundation::HWND>, hdc: HDC) -> i32 {
                windows_core::link!("user32.dll" "system" fn ReleaseDC(hwnd : super::super::Foundation::HWND, hdc : HDC) -> i32);
                unsafe { ReleaseDC(hwnd.unwrap_or(core::mem::zeroed()) as _, hdc) }
            }
            pub const SRCCOPY: ROP_CODE = ROP_CODE(13369376);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct STRETCH_BLT_MODE(pub i32);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct SYS_COLOR_INDEX(pub i32);
            #[inline]
            pub unsafe fn ScreenToClient(hwnd: super::super::Foundation::HWND, lppoint: *mut super::super::Foundation::POINT) -> windows_core::BOOL {
                windows_core::link!("user32.dll" "system" fn ScreenToClient(hwnd : super::super::Foundation::HWND, lppoint : *mut super::super::Foundation::POINT) -> windows_core::BOOL);
                unsafe { ScreenToClient(hwnd, lppoint as _) }
            }
            #[inline]
            pub unsafe fn SelectClipRgn(hdc: HDC, hrgn: Option<HRGN>) -> GDI_REGION_TYPE {
                windows_core::link!("gdi32.dll" "system" fn SelectClipRgn(hdc : HDC, hrgn : HRGN) -> GDI_REGION_TYPE);
                unsafe { SelectClipRgn(hdc, hrgn.unwrap_or(core::mem::zeroed()) as _) }
            }
            #[inline]
            pub unsafe fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ {
                windows_core::link!("gdi32.dll" "system" fn SelectObject(hdc : HDC, h : HGDIOBJ) -> HGDIOBJ);
                unsafe { SelectObject(hdc, h) }
            }
            #[inline]
            pub unsafe fn SetBkMode(hdc: HDC, mode: BACKGROUND_MODE) -> i32 {
                windows_core::link!("gdi32.dll" "system" fn SetBkMode(hdc : HDC, mode : i32) -> i32);
                unsafe { SetBkMode(hdc, mode.0 as _) }
            }
            #[inline]
            pub unsafe fn SetDCBrushColor(hdc: HDC, color: super::super::Foundation::COLORREF) -> super::super::Foundation::COLORREF {
                windows_core::link!("gdi32.dll" "system" fn SetDCBrushColor(hdc : HDC, color : super::super::Foundation::COLORREF) -> super::super::Foundation::COLORREF);
                unsafe { SetDCBrushColor(hdc, color) }
            }
            #[inline]
            pub unsafe fn SetPixelV(hdc: HDC, x: i32, y: i32, color: super::super::Foundation::COLORREF) -> windows_core::BOOL {
                windows_core::link!("gdi32.dll" "system" fn SetPixelV(hdc : HDC, x : i32, y : i32, color : super::super::Foundation::COLORREF) -> windows_core::BOOL);
                unsafe { SetPixelV(hdc, x, y, color) }
            }
            #[inline]
            pub unsafe fn SetStretchBltMode(hdc: HDC, mode: STRETCH_BLT_MODE) -> i32 {
                windows_core::link!("gdi32.dll" "system" fn SetStretchBltMode(hdc : HDC, mode : STRETCH_BLT_MODE) -> i32);
                unsafe { SetStretchBltMode(hdc, mode) }
            }
            #[inline]
            pub unsafe fn SetTextColor(hdc: HDC, color: super::super::Foundation::COLORREF) -> super::super::Foundation::COLORREF {
                windows_core::link!("gdi32.dll" "system" fn SetTextColor(hdc : HDC, color : super::super::Foundation::COLORREF) -> super::super::Foundation::COLORREF);
                unsafe { SetTextColor(hdc, color) }
            }
            #[inline]
            pub unsafe fn SetViewportOrgEx(hdc: HDC, x: i32, y: i32, lppt: Option<*mut super::super::Foundation::POINT>) -> windows_core::BOOL {
                windows_core::link!("gdi32.dll" "system" fn SetViewportOrgEx(hdc : HDC, x : i32, y : i32, lppt : *mut super::super::Foundation::POINT) -> windows_core::BOOL);
                unsafe { SetViewportOrgEx(hdc, x, y, lppt.unwrap_or(core::mem::zeroed()) as _) }
            }
            #[inline]
            pub unsafe fn StretchBlt(hdcdest: HDC, xdest: i32, ydest: i32, wdest: i32, hdest: i32, hdcsrc: Option<HDC>, xsrc: i32, ysrc: i32, wsrc: i32, hsrc: i32, rop: ROP_CODE) -> windows_core::BOOL {
                windows_core::link!("gdi32.dll" "system" fn StretchBlt(hdcdest : HDC, xdest : i32, ydest : i32, wdest : i32, hdest : i32, hdcsrc : HDC, xsrc : i32, ysrc : i32, wsrc : i32, hsrc : i32, rop : ROP_CODE) -> windows_core::BOOL);
                unsafe { StretchBlt(hdcdest, xdest, ydest, wdest, hdest, hdcsrc.unwrap_or(core::mem::zeroed()) as _, xsrc, ysrc, wsrc, hsrc, rop) }
            }
            pub const TRANSPARENT: BACKGROUND_MODE = BACKGROUND_MODE(1);
            #[inline]
            pub unsafe fn UpdateWindow(hwnd: super::super::Foundation::HWND) -> windows_core::BOOL {
                windows_core::link!("user32.dll" "system" fn UpdateWindow(hwnd : super::super::Foundation::HWND) -> windows_core::BOOL);
                unsafe { UpdateWindow(hwnd) }
            }
            #[inline]
            pub unsafe fn ValidateRect(hwnd: Option<super::super::Foundation::HWND>, lprect: Option<*const super::super::Foundation::RECT>) -> windows_core::BOOL {
                windows_core::link!("user32.dll" "system" fn ValidateRect(hwnd : super::super::Foundation::HWND, lprect : *const super::super::Foundation::RECT) -> windows_core::BOOL);
                unsafe { ValidateRect(hwnd.unwrap_or(core::mem::zeroed()) as _, lprect.unwrap_or(core::mem::zeroed()) as _) }
            }
        }
    }
    pub mod Networking {
        pub mod WinHttp {
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct WINHTTP_ACCESS_TYPE(pub u32);
            pub const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: WINHTTP_ACCESS_TYPE = WINHTTP_ACCESS_TYPE(4);
            pub const WINHTTP_ACCESS_TYPE_NAMED_PROXY: WINHTTP_ACCESS_TYPE = WINHTTP_ACCESS_TYPE(3);
            pub const WINHTTP_ACCESS_TYPE_NO_PROXY: WINHTTP_ACCESS_TYPE = WINHTTP_ACCESS_TYPE(1);
            pub const WINHTTP_ADDREQ_FLAG_ADD: u32 = 536870912;
            pub const WINHTTP_ADDREQ_FLAG_REPLACE: u32 = 2147483648;
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct WINHTTP_ASYNC_RESULT {
                pub dwResult: usize,
                pub dwError: u32,
            }
            pub const WINHTTP_CALLBACK_STATUS_DATA_AVAILABLE: u32 = 262144;
            pub const WINHTTP_CALLBACK_STATUS_HANDLE_CLOSING: u32 = 2048;
            pub const WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE: u32 = 131072;
            pub const WINHTTP_CALLBACK_STATUS_READ_COMPLETE: u32 = 524288;
            pub const WINHTTP_CALLBACK_STATUS_REQUEST_ERROR: u32 = 2097152;
            pub const WINHTTP_CALLBACK_STATUS_SENDREQUEST_COMPLETE: u32 = 4194304;
            pub const WINHTTP_DECOMPRESSION_FLAG_DEFLATE: u32 = 2;
            pub const WINHTTP_DECOMPRESSION_FLAG_GZIP: u32 = 1;
            pub const WINHTTP_DISABLE_REDIRECTS: u32 = 2;
            pub const WINHTTP_FLAG_ASYNC: u32 = 268435456;
            pub const WINHTTP_FLAG_ESCAPE_DISABLE: WINHTTP_OPEN_REQUEST_FLAGS = WINHTTP_OPEN_REQUEST_FLAGS(64);
            pub const WINHTTP_FLAG_SECURE: WINHTTP_OPEN_REQUEST_FLAGS = WINHTTP_OPEN_REQUEST_FLAGS(8388608);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct WINHTTP_OPEN_REQUEST_FLAGS(pub u32);
            impl WINHTTP_OPEN_REQUEST_FLAGS {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for WINHTTP_OPEN_REQUEST_FLAGS {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for WINHTTP_OPEN_REQUEST_FLAGS {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for WINHTTP_OPEN_REQUEST_FLAGS {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for WINHTTP_OPEN_REQUEST_FLAGS {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for WINHTTP_OPEN_REQUEST_FLAGS {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            pub const WINHTTP_OPTION_CONTEXT_VALUE: u32 = 45;
            pub const WINHTTP_OPTION_DECOMPRESSION: u32 = 118;
            pub const WINHTTP_OPTION_DISABLE_FEATURE: u32 = 63;
            pub const WINHTTP_OPTION_ENABLE_HTTP_PROTOCOL: u32 = 133;
            pub const WINHTTP_OPTION_PROXY_PASSWORD: u32 = 4099;
            pub const WINHTTP_OPTION_PROXY_USERNAME: u32 = 4098;
            pub const WINHTTP_OPTION_TLS_FALSE_START: u32 = 154;
            pub const WINHTTP_PROTOCOL_FLAG_HTTP2: u32 = 1;
            pub const WINHTTP_QUERY_FLAG_NUMBER: u32 = 536870912;
            pub const WINHTTP_QUERY_RAW_HEADERS_CRLF: u32 = 22;
            pub const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
            pub type WINHTTP_STATUS_CALLBACK = Option<unsafe extern "system" fn(hinternet: *mut core::ffi::c_void, dwcontext: usize, dwinternetstatus: u32, lpvstatusinformation: *mut core::ffi::c_void, dwstatusinformationlength: u32)>;
            #[inline]
            pub unsafe fn WinHttpAddRequestHeaders(hrequest: *mut core::ffi::c_void, lpszheaders: &[u16], dwmodifiers: u32) -> windows_core::Result<()> {
                windows_core::link!("winhttp.dll" "system" fn WinHttpAddRequestHeaders(hrequest : *mut core::ffi::c_void, lpszheaders : windows_core::PCWSTR, dwheaderslength : u32, dwmodifiers : u32) -> windows_core::BOOL);
                unsafe { WinHttpAddRequestHeaders(hrequest as _, core::mem::transmute(lpszheaders.as_ptr()), lpszheaders.len().try_into().unwrap(), dwmodifiers).ok() }
            }
            #[inline]
            pub unsafe fn WinHttpCloseHandle(hinternet: *mut core::ffi::c_void) -> windows_core::Result<()> {
                windows_core::link!("winhttp.dll" "system" fn WinHttpCloseHandle(hinternet : *mut core::ffi::c_void) -> windows_core::BOOL);
                unsafe { WinHttpCloseHandle(hinternet as _).ok() }
            }
            #[inline]
            pub unsafe fn WinHttpConnect<P1>(hsession: *mut core::ffi::c_void, pswzservername: P1, nserverport: u16, dwreserved: u32) -> *mut core::ffi::c_void
            where
                P1: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("winhttp.dll" "system" fn WinHttpConnect(hsession : *mut core::ffi::c_void, pswzservername : windows_core::PCWSTR, nserverport : u16, dwreserved : u32) -> *mut core::ffi::c_void);
                unsafe { WinHttpConnect(hsession as _, pswzservername.param().abi(), nserverport, dwreserved) }
            }
            #[inline]
            pub unsafe fn WinHttpOpen<P0, P2, P3>(pszagentw: P0, dwaccesstype: WINHTTP_ACCESS_TYPE, pszproxyw: P2, pszproxybypassw: P3, dwflags: u32) -> *mut core::ffi::c_void
            where
                P0: windows_core::Param<windows_core::PCWSTR>,
                P2: windows_core::Param<windows_core::PCWSTR>,
                P3: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("winhttp.dll" "system" fn WinHttpOpen(pszagentw : windows_core::PCWSTR, dwaccesstype : WINHTTP_ACCESS_TYPE, pszproxyw : windows_core::PCWSTR, pszproxybypassw : windows_core::PCWSTR, dwflags : u32) -> *mut core::ffi::c_void);
                unsafe { WinHttpOpen(pszagentw.param().abi(), dwaccesstype, pszproxyw.param().abi(), pszproxybypassw.param().abi(), dwflags) }
            }
            #[inline]
            pub unsafe fn WinHttpOpenRequest<P1, P2, P3, P4>(hconnect: *mut core::ffi::c_void, pwszverb: P1, pwszobjectname: P2, pwszversion: P3, pwszreferrer: P4, ppwszaccepttypes: *const windows_core::PCWSTR, dwflags: WINHTTP_OPEN_REQUEST_FLAGS) -> *mut core::ffi::c_void
            where
                P1: windows_core::Param<windows_core::PCWSTR>,
                P2: windows_core::Param<windows_core::PCWSTR>,
                P3: windows_core::Param<windows_core::PCWSTR>,
                P4: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("winhttp.dll" "system" fn WinHttpOpenRequest(hconnect : *mut core::ffi::c_void, pwszverb : windows_core::PCWSTR, pwszobjectname : windows_core::PCWSTR, pwszversion : windows_core::PCWSTR, pwszreferrer : windows_core::PCWSTR, ppwszaccepttypes : *const windows_core::PCWSTR, dwflags : WINHTTP_OPEN_REQUEST_FLAGS) -> *mut core::ffi::c_void);
                unsafe { WinHttpOpenRequest(hconnect as _, pwszverb.param().abi(), pwszobjectname.param().abi(), pwszversion.param().abi(), pwszreferrer.param().abi(), ppwszaccepttypes, dwflags) }
            }
            #[inline]
            pub unsafe fn WinHttpQueryDataAvailable(hrequest: *mut core::ffi::c_void, lpdwnumberofbytesavailable: *mut u32) -> windows_core::Result<()> {
                windows_core::link!("winhttp.dll" "system" fn WinHttpQueryDataAvailable(hrequest : *mut core::ffi::c_void, lpdwnumberofbytesavailable : *mut u32) -> windows_core::BOOL);
                unsafe { WinHttpQueryDataAvailable(hrequest as _, lpdwnumberofbytesavailable as _).ok() }
            }
            #[inline]
            pub unsafe fn WinHttpQueryHeaders<P2>(hrequest: *mut core::ffi::c_void, dwinfolevel: u32, pwszname: P2, lpbuffer: Option<*mut core::ffi::c_void>, lpdwbufferlength: *mut u32, lpdwindex: *mut u32) -> windows_core::Result<()>
            where
                P2: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("winhttp.dll" "system" fn WinHttpQueryHeaders(hrequest : *mut core::ffi::c_void, dwinfolevel : u32, pwszname : windows_core::PCWSTR, lpbuffer : *mut core::ffi::c_void, lpdwbufferlength : *mut u32, lpdwindex : *mut u32) -> windows_core::BOOL);
                unsafe { WinHttpQueryHeaders(hrequest as _, dwinfolevel, pwszname.param().abi(), lpbuffer.unwrap_or(core::mem::zeroed()) as _, lpdwbufferlength as _, lpdwindex as _).ok() }
            }
            #[inline]
            pub unsafe fn WinHttpReadData(hrequest: *mut core::ffi::c_void, lpbuffer: *mut core::ffi::c_void, dwnumberofbytestoread: u32, lpdwnumberofbytesread: *mut u32) -> windows_core::Result<()> {
                windows_core::link!("winhttp.dll" "system" fn WinHttpReadData(hrequest : *mut core::ffi::c_void, lpbuffer : *mut core::ffi::c_void, dwnumberofbytestoread : u32, lpdwnumberofbytesread : *mut u32) -> windows_core::BOOL);
                unsafe { WinHttpReadData(hrequest as _, lpbuffer as _, dwnumberofbytestoread, lpdwnumberofbytesread as _).ok() }
            }
            #[inline]
            pub unsafe fn WinHttpReceiveResponse(hrequest: *mut core::ffi::c_void, lpreserved: *mut core::ffi::c_void) -> windows_core::Result<()> {
                windows_core::link!("winhttp.dll" "system" fn WinHttpReceiveResponse(hrequest : *mut core::ffi::c_void, lpreserved : *mut core::ffi::c_void) -> windows_core::BOOL);
                unsafe { WinHttpReceiveResponse(hrequest as _, lpreserved as _).ok() }
            }
            #[inline]
            pub unsafe fn WinHttpSendRequest(hrequest: *mut core::ffi::c_void, lpszheaders: Option<&[u16]>, lpoptional: Option<*const core::ffi::c_void>, dwoptionallength: u32, dwtotallength: u32, dwcontext: usize) -> windows_core::Result<()> {
                windows_core::link!("winhttp.dll" "system" fn WinHttpSendRequest(hrequest : *mut core::ffi::c_void, lpszheaders : windows_core::PCWSTR, dwheaderslength : u32, lpoptional : *const core::ffi::c_void, dwoptionallength : u32, dwtotallength : u32, dwcontext : usize) -> windows_core::BOOL);
                unsafe { WinHttpSendRequest(hrequest as _, core::mem::transmute(lpszheaders.as_deref().map_or(core::ptr::null(), |slice| slice.as_ptr())), lpszheaders.as_deref().map_or(0, |slice| slice.len().try_into().unwrap()), lpoptional.unwrap_or(core::mem::zeroed()) as _, dwoptionallength, dwtotallength, dwcontext).ok() }
            }
            #[inline]
            pub unsafe fn WinHttpSetOption(hinternet: Option<*const core::ffi::c_void>, dwoption: u32, lpbuffer: Option<&[u8]>) -> windows_core::Result<()> {
                windows_core::link!("winhttp.dll" "system" fn WinHttpSetOption(hinternet : *const core::ffi::c_void, dwoption : u32, lpbuffer : *const core::ffi::c_void, dwbufferlength : u32) -> windows_core::BOOL);
                unsafe { WinHttpSetOption(hinternet.unwrap_or(core::mem::zeroed()) as _, dwoption, core::mem::transmute(lpbuffer.as_deref().map_or(core::ptr::null(), |slice| slice.as_ptr())), lpbuffer.as_deref().map_or(0, |slice| slice.len().try_into().unwrap())).ok() }
            }
            #[inline]
            pub unsafe fn WinHttpSetStatusCallback(hinternet: *mut core::ffi::c_void, lpfninternetcallback: WINHTTP_STATUS_CALLBACK, dwnotificationflags: u32, dwreserved: usize) -> WINHTTP_STATUS_CALLBACK {
                windows_core::link!("winhttp.dll" "system" fn WinHttpSetStatusCallback(hinternet : *mut core::ffi::c_void, lpfninternetcallback : WINHTTP_STATUS_CALLBACK, dwnotificationflags : u32, dwreserved : usize) -> WINHTTP_STATUS_CALLBACK);
                unsafe { WinHttpSetStatusCallback(hinternet as _, lpfninternetcallback, dwnotificationflags, dwreserved) }
            }
            #[inline]
            pub unsafe fn WinHttpSetTimeouts(hinternet: *mut core::ffi::c_void, nresolvetimeout: i32, nconnecttimeout: i32, nsendtimeout: i32, nreceivetimeout: i32) -> windows_core::Result<()> {
                windows_core::link!("winhttp.dll" "system" fn WinHttpSetTimeouts(hinternet : *mut core::ffi::c_void, nresolvetimeout : i32, nconnecttimeout : i32, nsendtimeout : i32, nreceivetimeout : i32) -> windows_core::BOOL);
                unsafe { WinHttpSetTimeouts(hinternet as _, nresolvetimeout, nconnecttimeout, nsendtimeout, nreceivetimeout).ok() }
            }
        }
        pub mod WinSock {
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct ADDRESS_FAMILY(pub u16);
            pub const AF_INET: ADDRESS_FAMILY = ADDRESS_FAMILY(2);
            pub const FD_ACCEPT: u32 = 8;
            pub const FD_CLOSE: u32 = 32;
            pub const FD_READ: u32 = 1;
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Eq, PartialEq)]
            pub struct FD_SET {
                pub fd_count: u32,
                pub fd_array: [SOCKET; 64],
            }
            impl Default for FD_SET {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy)]
            pub struct IN_ADDR {
                pub S_un: IN_ADDR_0,
            }
            impl Default for IN_ADDR {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy)]
            pub union IN_ADDR_0 {
                pub S_un_b: IN_ADDR_0_0,
                pub S_un_w: IN_ADDR_0_1,
                pub S_addr: u32,
            }
            impl Default for IN_ADDR_0 {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct IN_ADDR_0_0 {
                pub s_b1: u8,
                pub s_b2: u8,
                pub s_b3: u8,
                pub s_b4: u8,
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct IN_ADDR_0_1 {
                pub s_w1: u16,
                pub s_w2: u16,
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct IPPROTO(pub i32);
            pub const IPPROTO_TCP: IPPROTO = IPPROTO(6);
            pub const SD_SEND: WINSOCK_SHUTDOWN_HOW = WINSOCK_SHUTDOWN_HOW(1);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct SEND_RECV_FLAGS(pub i32);
            impl SEND_RECV_FLAGS {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for SEND_RECV_FLAGS {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for SEND_RECV_FLAGS {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for SEND_RECV_FLAGS {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for SEND_RECV_FLAGS {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for SEND_RECV_FLAGS {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Eq, PartialEq)]
            pub struct SOCKADDR {
                pub sa_family: ADDRESS_FAMILY,
                pub sa_data: [i8; 14],
            }
            impl Default for SOCKADDR {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy)]
            pub struct SOCKADDR_IN {
                pub sin_family: ADDRESS_FAMILY,
                pub sin_port: u16,
                pub sin_addr: IN_ADDR,
                pub sin_zero: [i8; 8],
            }
            impl Default for SOCKADDR_IN {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
            pub struct SOCKET(pub usize);
            impl SOCKET {
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1 as _
                }
            }
            impl windows_core::Free for SOCKET {
                #[inline]
                unsafe fn free(&mut self) {
                    if !self.is_invalid() {
                        windows_core::link!("ws2_32.dll" "system" fn closesocket(s : usize) -> i32);
                        unsafe {
                            closesocket(self.0);
                        }
                    }
                }
            }
            pub const SOCK_STREAM: WINSOCK_SOCKET_TYPE = WINSOCK_SOCKET_TYPE(1);
            pub const SOL_SOCKET: i32 = 65535;
            pub const SO_EXCLUSIVEADDRUSE: i32 = -5;
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct TIMEVAL {
                pub tv_sec: i32,
                pub tv_usec: i32,
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct WINSOCK_SHUTDOWN_HOW(pub i32);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct WINSOCK_SOCKET_TYPE(pub i32);
            #[inline]
            pub unsafe fn WSAAsyncSelect(s: SOCKET, hwnd: super::super::Foundation::HWND, wmsg: u32, levent: i32) -> i32 {
                windows_core::link!("ws2_32.dll" "system" fn WSAAsyncSelect(s : SOCKET, hwnd : super::super::Foundation::HWND, wmsg : u32, levent : i32) -> i32);
                unsafe { WSAAsyncSelect(s, hwnd, wmsg, levent) }
            }
            #[repr(C)]
            #[cfg(target_arch = "x86")]
            #[derive(Clone, Copy, Debug, Eq, PartialEq)]
            pub struct WSADATA {
                pub wVersion: u16,
                pub wHighVersion: u16,
                pub szDescription: [i8; 257],
                pub szSystemStatus: [i8; 129],
                pub iMaxSockets: u16,
                pub iMaxUdpDg: u16,
                pub lpVendorInfo: windows_core::PSTR,
            }
            #[cfg(target_arch = "x86")]
            impl Default for WSADATA {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(C)]
            #[cfg(any(target_arch = "aarch64", target_arch = "arm64ec", target_arch = "x86_64"))]
            #[derive(Clone, Copy, Debug, Eq, PartialEq)]
            pub struct WSADATA {
                pub wVersion: u16,
                pub wHighVersion: u16,
                pub iMaxSockets: u16,
                pub iMaxUdpDg: u16,
                pub lpVendorInfo: windows_core::PSTR,
                pub szDescription: [i8; 257],
                pub szSystemStatus: [i8; 129],
            }
            #[cfg(any(target_arch = "aarch64", target_arch = "arm64ec", target_arch = "x86_64"))]
            impl Default for WSADATA {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[inline]
            pub unsafe fn WSAStartup(wversionrequested: u16, lpwsadata: *mut WSADATA) -> i32 {
                windows_core::link!("ws2_32.dll" "system" fn WSAStartup(wversionrequested : u16, lpwsadata : *mut WSADATA) -> i32);
                unsafe { WSAStartup(wversionrequested, lpwsadata as _) }
            }
            #[inline]
            pub unsafe fn accept(s: SOCKET, addr: Option<*mut SOCKADDR>, addrlen: Option<*mut i32>) -> windows_core::Result<SOCKET> {
                windows_core::link!("ws2_32.dll" "system" fn accept(s : SOCKET, addr : *mut SOCKADDR, addrlen : *mut i32) -> SOCKET);
                let result__ = unsafe { accept(s, addr.unwrap_or(core::mem::zeroed()) as _, addrlen.unwrap_or(core::mem::zeroed()) as _) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
            #[inline]
            pub unsafe fn bind(s: SOCKET, name: *const SOCKADDR, namelen: i32) -> i32 {
                windows_core::link!("ws2_32.dll" "system" fn bind(s : SOCKET, name : *const SOCKADDR, namelen : i32) -> i32);
                unsafe { bind(s, name, namelen) }
            }
            #[inline]
            pub unsafe fn closesocket(s: SOCKET) -> i32 {
                windows_core::link!("ws2_32.dll" "system" fn closesocket(s : SOCKET) -> i32);
                unsafe { closesocket(s) }
            }
            #[inline]
            pub unsafe fn connect(s: SOCKET, name: *const SOCKADDR, namelen: i32) -> i32 {
                windows_core::link!("ws2_32.dll" "system" fn connect(s : SOCKET, name : *const SOCKADDR, namelen : i32) -> i32);
                unsafe { connect(s, name, namelen) }
            }
            #[inline]
            pub unsafe fn listen(s: SOCKET, backlog: i32) -> i32 {
                windows_core::link!("ws2_32.dll" "system" fn listen(s : SOCKET, backlog : i32) -> i32);
                unsafe { listen(s, backlog) }
            }
            #[inline]
            pub unsafe fn recv(s: SOCKET, buf: &mut [u8], flags: SEND_RECV_FLAGS) -> i32 {
                windows_core::link!("ws2_32.dll" "system" fn recv(s : SOCKET, buf : windows_core::PSTR, len : i32, flags : SEND_RECV_FLAGS) -> i32);
                unsafe { recv(s, core::mem::transmute(buf.as_mut_ptr()), buf.len().try_into().unwrap(), flags) }
            }
            #[inline]
            pub unsafe fn select(nfds: i32, readfds: Option<*mut FD_SET>, writefds: Option<*mut FD_SET>, exceptfds: Option<*mut FD_SET>, timeout: Option<*const TIMEVAL>) -> i32 {
                windows_core::link!("ws2_32.dll" "system" fn select(nfds : i32, readfds : *mut FD_SET, writefds : *mut FD_SET, exceptfds : *mut FD_SET, timeout : *const TIMEVAL) -> i32);
                unsafe { select(nfds, readfds.unwrap_or(core::mem::zeroed()) as _, writefds.unwrap_or(core::mem::zeroed()) as _, exceptfds.unwrap_or(core::mem::zeroed()) as _, timeout.unwrap_or(core::mem::zeroed()) as _) }
            }
            #[inline]
            pub unsafe fn send(s: SOCKET, buf: &[u8], flags: SEND_RECV_FLAGS) -> i32 {
                windows_core::link!("ws2_32.dll" "system" fn send(s : SOCKET, buf : windows_core::PCSTR, len : i32, flags : SEND_RECV_FLAGS) -> i32);
                unsafe { send(s, core::mem::transmute(buf.as_ptr()), buf.len().try_into().unwrap(), flags) }
            }
            #[inline]
            pub unsafe fn setsockopt(s: SOCKET, level: i32, optname: i32, optval: Option<&[u8]>) -> i32 {
                windows_core::link!("ws2_32.dll" "system" fn setsockopt(s : SOCKET, level : i32, optname : i32, optval : windows_core::PCSTR, optlen : i32) -> i32);
                unsafe { setsockopt(s, level, optname, core::mem::transmute(optval.as_deref().map_or(core::ptr::null(), |slice| slice.as_ptr())), optval.as_deref().map_or(0, |slice| slice.len().try_into().unwrap())) }
            }
            #[inline]
            pub unsafe fn shutdown(s: SOCKET, how: WINSOCK_SHUTDOWN_HOW) -> i32 {
                windows_core::link!("ws2_32.dll" "system" fn shutdown(s : SOCKET, how : WINSOCK_SHUTDOWN_HOW) -> i32);
                unsafe { shutdown(s, how) }
            }
            #[inline]
            pub unsafe fn socket(af: i32, r#type: WINSOCK_SOCKET_TYPE, protocol: i32) -> windows_core::Result<SOCKET> {
                windows_core::link!("ws2_32.dll" "system" fn socket(af : i32, r#type : WINSOCK_SOCKET_TYPE, protocol : i32) -> SOCKET);
                let result__ = unsafe { socket(af, r#type, protocol) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
        }
    }
    pub mod Security {
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct SECURITY_ATTRIBUTES {
            pub nLength: u32,
            pub lpSecurityDescriptor: *mut core::ffi::c_void,
            pub bInheritHandle: windows_core::BOOL,
        }
        impl Default for SECURITY_ATTRIBUTES {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
    }
    pub mod System {
        pub mod Com {
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct CLSCTX(pub u32);
            impl CLSCTX {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for CLSCTX {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for CLSCTX {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for CLSCTX {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for CLSCTX {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for CLSCTX {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            pub const CLSCTX_INPROC_SERVER: CLSCTX = CLSCTX(1);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct COINIT(pub i32);
            impl COINIT {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for COINIT {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for COINIT {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for COINIT {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for COINIT {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for COINIT {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            pub const COINIT_MULTITHREADED: COINIT = COINIT(0);
            #[inline]
            pub unsafe fn CoCreateInstance<P1, T>(rclsid: *const windows_core::GUID, punkouter: P1, dwclscontext: CLSCTX) -> windows_core::Result<T>
            where
                P1: windows_core::Param<windows_core::IUnknown>,
                T: windows_core::Interface,
            {
                windows_core::link!("ole32.dll" "system" fn CoCreateInstance(rclsid : *const windows_core::GUID, punkouter : *mut core::ffi::c_void, dwclscontext : CLSCTX, riid : *const windows_core::GUID, ppv : *mut *mut core::ffi::c_void) -> windows_core::HRESULT);
                let mut result__ = core::ptr::null_mut();
                unsafe { CoCreateInstance(rclsid, punkouter.param().abi(), dwclscontext, &T::IID, &mut result__).and_then(|| windows_core::imp::from_abi(result__)) }
            }
            #[inline]
            pub unsafe fn CoInitializeEx(pvreserved: Option<*const core::ffi::c_void>, dwcoinit: COINIT) -> windows_core::HRESULT {
                windows_core::link!("ole32.dll" "system" fn CoInitializeEx(pvreserved : *const core::ffi::c_void, dwcoinit : u32) -> windows_core::HRESULT);
                unsafe { CoInitializeEx(pvreserved.unwrap_or(core::mem::zeroed()) as _, dwcoinit.0 as _) }
            }
        }
        pub mod DataExchange {
            #[inline]
            pub unsafe fn AddClipboardFormatListener(hwnd: super::super::Foundation::HWND) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn AddClipboardFormatListener(hwnd : super::super::Foundation::HWND) -> windows_core::BOOL);
                unsafe { AddClipboardFormatListener(hwnd).ok() }
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Eq, PartialEq)]
            pub struct COPYDATASTRUCT {
                pub dwData: usize,
                pub cbData: u32,
                pub lpData: *mut core::ffi::c_void,
            }
            impl Default for COPYDATASTRUCT {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[inline]
            pub unsafe fn CloseClipboard() -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn CloseClipboard() -> windows_core::BOOL);
                unsafe { CloseClipboard().ok() }
            }
            #[inline]
            pub unsafe fn EmptyClipboard() -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn EmptyClipboard() -> windows_core::BOOL);
                unsafe { EmptyClipboard().ok() }
            }
            #[inline]
            pub unsafe fn EnumClipboardFormats(format: u32) -> u32 {
                windows_core::link!("user32.dll" "system" fn EnumClipboardFormats(format : u32) -> u32);
                unsafe { EnumClipboardFormats(format) }
            }
            #[inline]
            pub unsafe fn GetClipboardData(uformat: u32) -> windows_core::Result<super::super::Foundation::HANDLE> {
                windows_core::link!("user32.dll" "system" fn GetClipboardData(uformat : u32) -> super::super::Foundation::HANDLE);
                let result__ = unsafe { GetClipboardData(uformat) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
            #[inline]
            pub unsafe fn GetClipboardSequenceNumber() -> u32 {
                windows_core::link!("user32.dll" "system" fn GetClipboardSequenceNumber() -> u32);
                unsafe { GetClipboardSequenceNumber() }
            }
            #[inline]
            pub unsafe fn IsClipboardFormatAvailable(format: u32) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn IsClipboardFormatAvailable(format : u32) -> windows_core::BOOL);
                unsafe { IsClipboardFormatAvailable(format).ok() }
            }
            #[inline]
            pub unsafe fn OpenClipboard(hwndnewowner: Option<super::super::Foundation::HWND>) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn OpenClipboard(hwndnewowner : super::super::Foundation::HWND) -> windows_core::BOOL);
                unsafe { OpenClipboard(hwndnewowner.unwrap_or(core::mem::zeroed()) as _).ok() }
            }
            #[inline]
            pub unsafe fn RegisterClipboardFormatW<P0>(lpszformat: P0) -> u32
            where
                P0: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("user32.dll" "system" fn RegisterClipboardFormatW(lpszformat : windows_core::PCWSTR) -> u32);
                unsafe { RegisterClipboardFormatW(lpszformat.param().abi()) }
            }
            #[inline]
            pub unsafe fn RemoveClipboardFormatListener(hwnd: super::super::Foundation::HWND) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn RemoveClipboardFormatListener(hwnd : super::super::Foundation::HWND) -> windows_core::BOOL);
                unsafe { RemoveClipboardFormatListener(hwnd).ok() }
            }
            #[inline]
            pub unsafe fn SetClipboardData(uformat: u32, hmem: Option<super::super::Foundation::HANDLE>) -> windows_core::Result<super::super::Foundation::HANDLE> {
                windows_core::link!("user32.dll" "system" fn SetClipboardData(uformat : u32, hmem : super::super::Foundation::HANDLE) -> super::super::Foundation::HANDLE);
                let result__ = unsafe { SetClipboardData(uformat, hmem.unwrap_or(core::mem::zeroed()) as _) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
        }
        pub mod JobObjects {
            #[inline]
            pub unsafe fn AssignProcessToJobObject(hjob: super::super::Foundation::HANDLE, hprocess: super::super::Foundation::HANDLE) -> windows_core::Result<()> {
                windows_core::link!("kernel32.dll" "system" fn AssignProcessToJobObject(hjob : super::super::Foundation::HANDLE, hprocess : super::super::Foundation::HANDLE) -> windows_core::BOOL);
                unsafe { AssignProcessToJobObject(hjob, hprocess).ok() }
            }
            #[inline]
            pub unsafe fn CreateJobObjectW<P1>(lpjobattributes: Option<*const super::super::Security::SECURITY_ATTRIBUTES>, lpname: P1) -> windows_core::Result<super::super::Foundation::HANDLE>
            where
                P1: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("kernel32.dll" "system" fn CreateJobObjectW(lpjobattributes : *const super::super::Security::SECURITY_ATTRIBUTES, lpname : windows_core::PCWSTR) -> super::super::Foundation::HANDLE);
                let result__ = unsafe { CreateJobObjectW(lpjobattributes.unwrap_or(core::mem::zeroed()) as _, lpname.param().abi()) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct JOBOBJECTINFOCLASS(pub i32);
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct JOBOBJECT_BASIC_LIMIT_INFORMATION {
                pub PerProcessUserTimeLimit: i64,
                pub PerJobUserTimeLimit: i64,
                pub LimitFlags: JOB_OBJECT_LIMIT,
                pub MinimumWorkingSetSize: usize,
                pub MaximumWorkingSetSize: usize,
                pub ActiveProcessLimit: u32,
                pub Affinity: usize,
                pub PriorityClass: u32,
                pub SchedulingClass: u32,
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct JOBOBJECT_EXTENDED_LIMIT_INFORMATION {
                pub BasicLimitInformation: JOBOBJECT_BASIC_LIMIT_INFORMATION,
                pub IoInfo: super::Threading::IO_COUNTERS,
                pub ProcessMemoryLimit: usize,
                pub JobMemoryLimit: usize,
                pub PeakProcessMemoryUsed: usize,
                pub PeakJobMemoryUsed: usize,
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct JOB_OBJECT_LIMIT(pub u32);
            impl JOB_OBJECT_LIMIT {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for JOB_OBJECT_LIMIT {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for JOB_OBJECT_LIMIT {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for JOB_OBJECT_LIMIT {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for JOB_OBJECT_LIMIT {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for JOB_OBJECT_LIMIT {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            pub const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: JOB_OBJECT_LIMIT = JOB_OBJECT_LIMIT(8192);
            pub const JobObjectExtendedLimitInformation: JOBOBJECTINFOCLASS = JOBOBJECTINFOCLASS(9);
            #[inline]
            pub unsafe fn SetInformationJobObject(hjob: super::super::Foundation::HANDLE, jobobjectinformationclass: JOBOBJECTINFOCLASS, lpjobobjectinformation: *const core::ffi::c_void, cbjobobjectinformationlength: u32) -> windows_core::Result<()> {
                windows_core::link!("kernel32.dll" "system" fn SetInformationJobObject(hjob : super::super::Foundation::HANDLE, jobobjectinformationclass : JOBOBJECTINFOCLASS, lpjobobjectinformation : *const core::ffi::c_void, cbjobobjectinformationlength : u32) -> windows_core::BOOL);
                unsafe { SetInformationJobObject(hjob, jobobjectinformationclass, lpjobobjectinformation, cbjobobjectinformationlength).ok() }
            }
            #[inline]
            pub unsafe fn TerminateJobObject(hjob: super::super::Foundation::HANDLE, uexitcode: u32) -> windows_core::Result<()> {
                windows_core::link!("kernel32.dll" "system" fn TerminateJobObject(hjob : super::super::Foundation::HANDLE, uexitcode : u32) -> windows_core::BOOL);
                unsafe { TerminateJobObject(hjob, uexitcode).ok() }
            }
        }
        pub mod LibraryLoader {
            #[inline]
            pub unsafe fn GetModuleFileNameW(hmodule: Option<super::super::Foundation::HMODULE>, lpfilename: &mut [u16]) -> u32 {
                windows_core::link!("kernel32.dll" "system" fn GetModuleFileNameW(hmodule : super::super::Foundation::HMODULE, lpfilename : windows_core::PWSTR, nsize : u32) -> u32);
                unsafe { GetModuleFileNameW(hmodule.unwrap_or(core::mem::zeroed()) as _, core::mem::transmute(lpfilename.as_mut_ptr()), lpfilename.len().try_into().unwrap()) }
            }
            #[inline]
            pub unsafe fn GetModuleHandleW<P0>(lpmodulename: P0) -> windows_core::Result<super::super::Foundation::HMODULE>
            where
                P0: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("kernel32.dll" "system" fn GetModuleHandleW(lpmodulename : windows_core::PCWSTR) -> super::super::Foundation::HMODULE);
                let result__ = unsafe { GetModuleHandleW(lpmodulename.param().abi()) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
            #[inline]
            pub unsafe fn GetProcAddress<P1>(hmodule: super::super::Foundation::HMODULE, lpprocname: P1) -> super::super::Foundation::FARPROC
            where
                P1: windows_core::Param<windows_core::PCSTR>,
            {
                windows_core::link!("kernel32.dll" "system" fn GetProcAddress(hmodule : super::super::Foundation::HMODULE, lpprocname : windows_core::PCSTR) -> super::super::Foundation::FARPROC);
                unsafe { GetProcAddress(hmodule, lpprocname.param().abi()) }
            }
            #[inline]
            pub unsafe fn LoadLibraryW<P0>(lplibfilename: P0) -> windows_core::Result<super::super::Foundation::HMODULE>
            where
                P0: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("kernel32.dll" "system" fn LoadLibraryW(lplibfilename : windows_core::PCWSTR) -> super::super::Foundation::HMODULE);
                let result__ = unsafe { LoadLibraryW(lplibfilename.param().abi()) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
        }
        pub mod Memory {
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct GLOBAL_ALLOC_FLAGS(pub u32);
            impl GLOBAL_ALLOC_FLAGS {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for GLOBAL_ALLOC_FLAGS {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for GLOBAL_ALLOC_FLAGS {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for GLOBAL_ALLOC_FLAGS {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for GLOBAL_ALLOC_FLAGS {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for GLOBAL_ALLOC_FLAGS {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            pub const GMEM_MOVEABLE: GLOBAL_ALLOC_FLAGS = GLOBAL_ALLOC_FLAGS(2);
            #[inline]
            pub unsafe fn GetProcessHeap() -> windows_core::Result<super::super::Foundation::HANDLE> {
                windows_core::link!("kernel32.dll" "system" fn GetProcessHeap() -> super::super::Foundation::HANDLE);
                let result__ = unsafe { GetProcessHeap() };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
            #[inline]
            pub unsafe fn GlobalAlloc(uflags: GLOBAL_ALLOC_FLAGS, dwbytes: usize) -> windows_core::Result<super::super::Foundation::HGLOBAL> {
                windows_core::link!("kernel32.dll" "system" fn GlobalAlloc(uflags : GLOBAL_ALLOC_FLAGS, dwbytes : usize) -> super::super::Foundation::HGLOBAL);
                let result__ = unsafe { GlobalAlloc(uflags, dwbytes) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
            #[inline]
            pub unsafe fn GlobalLock(hmem: super::super::Foundation::HGLOBAL) -> *mut core::ffi::c_void {
                windows_core::link!("kernel32.dll" "system" fn GlobalLock(hmem : super::super::Foundation::HGLOBAL) -> *mut core::ffi::c_void);
                unsafe { GlobalLock(hmem) }
            }
            #[inline]
            pub unsafe fn GlobalSize(hmem: super::super::Foundation::HGLOBAL) -> usize {
                windows_core::link!("kernel32.dll" "system" fn GlobalSize(hmem : super::super::Foundation::HGLOBAL) -> usize);
                unsafe { GlobalSize(hmem) }
            }
            #[inline]
            pub unsafe fn GlobalUnlock(hmem: super::super::Foundation::HGLOBAL) -> windows_core::Result<()> {
                windows_core::link!("kernel32.dll" "system" fn GlobalUnlock(hmem : super::super::Foundation::HGLOBAL) -> windows_core::BOOL);
                unsafe { GlobalUnlock(hmem).ok() }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct HEAP_FLAGS(pub u32);
            impl HEAP_FLAGS {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for HEAP_FLAGS {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for HEAP_FLAGS {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for HEAP_FLAGS {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for HEAP_FLAGS {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for HEAP_FLAGS {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            #[inline]
            pub unsafe fn HeapCompact(hheap: super::super::Foundation::HANDLE, dwflags: HEAP_FLAGS) -> usize {
                windows_core::link!("kernel32.dll" "system" fn HeapCompact(hheap : super::super::Foundation::HANDLE, dwflags : HEAP_FLAGS) -> usize);
                unsafe { HeapCompact(hheap, dwflags) }
            }
        }
        pub mod Performance {
            pub const Counters: windows_core::GUID = windows_core::GUID::from_u128(0xb2b066d2_2aac_11cf_942f_008029004347);
            #[inline]
            pub unsafe fn QueryPerformanceFrequency(lpfrequency: *mut i64) -> windows_core::Result<()> {
                windows_core::link!("kernel32.dll" "system" fn QueryPerformanceFrequency(lpfrequency : *mut i64) -> windows_core::BOOL);
                unsafe { QueryPerformanceFrequency(lpfrequency as _).ok() }
            }
        }
        pub mod ProcessStatus {
            #[inline]
            pub unsafe fn K32EnumProcessModules(hprocess: super::super::Foundation::HANDLE, lphmodule: *mut super::super::Foundation::HMODULE, cb: u32, lpcbneeded: *mut u32) -> windows_core::BOOL {
                windows_core::link!("kernel32.dll" "system" fn K32EnumProcessModules(hprocess : super::super::Foundation::HANDLE, lphmodule : *mut super::super::Foundation::HMODULE, cb : u32, lpcbneeded : *mut u32) -> windows_core::BOOL);
                unsafe { K32EnumProcessModules(hprocess, lphmodule as _, cb, lpcbneeded as _) }
            }
            #[inline]
            pub unsafe fn K32GetProcessMemoryInfo(process: super::super::Foundation::HANDLE, ppsmemcounters: *mut PROCESS_MEMORY_COUNTERS, cb: u32) -> windows_core::BOOL {
                windows_core::link!("kernel32.dll" "system" fn K32GetProcessMemoryInfo(process : super::super::Foundation::HANDLE, ppsmemcounters : *mut PROCESS_MEMORY_COUNTERS, cb : u32) -> windows_core::BOOL);
                unsafe { K32GetProcessMemoryInfo(process, ppsmemcounters as _, cb) }
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct PROCESS_MEMORY_COUNTERS {
                pub cb: u32,
                pub PageFaultCount: u32,
                pub PeakWorkingSetSize: usize,
                pub WorkingSetSize: usize,
                pub QuotaPeakPagedPoolUsage: usize,
                pub QuotaPagedPoolUsage: usize,
                pub QuotaPeakNonPagedPoolUsage: usize,
                pub QuotaNonPagedPoolUsage: usize,
                pub PagefileUsage: usize,
                pub PeakPagefileUsage: usize,
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct PROCESS_MEMORY_COUNTERS_EX2 {
                pub cb: u32,
                pub PageFaultCount: u32,
                pub PeakWorkingSetSize: usize,
                pub WorkingSetSize: usize,
                pub QuotaPeakPagedPoolUsage: usize,
                pub QuotaPagedPoolUsage: usize,
                pub QuotaPeakNonPagedPoolUsage: usize,
                pub QuotaNonPagedPoolUsage: usize,
                pub PagefileUsage: usize,
                pub PeakPagefileUsage: usize,
                pub PrivateUsage: usize,
                pub PrivateWorkingSetSize: usize,
                pub SharedCommitUsage: u64,
            }
        }
        pub mod Registry {
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub struct HKEY(pub *mut core::ffi::c_void);
            impl Default for HKEY {
                fn default() -> Self {
                    Self(core::ptr::null_mut())
                }
            }
            impl HKEY {
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1 as _ || self.0 == 0 as _
                }
            }
            impl windows_core::Free for HKEY {
                #[inline]
                unsafe fn free(&mut self) {
                    if !self.is_invalid() {
                        windows_core::link!("advapi32.dll" "system" fn RegCloseKey(hkey : *mut core::ffi::c_void) -> u32);
                        unsafe {
                            RegCloseKey(self.0);
                        }
                    }
                }
            }
            pub const HKEY_CURRENT_USER: HKEY = HKEY(-2147483647 as _);
            pub const HKEY_LOCAL_MACHINE: HKEY = HKEY(-2147483646 as _);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct REG_ROUTINE_FLAGS(pub u32);
            impl REG_ROUTINE_FLAGS {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for REG_ROUTINE_FLAGS {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for REG_ROUTINE_FLAGS {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for REG_ROUTINE_FLAGS {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for REG_ROUTINE_FLAGS {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for REG_ROUTINE_FLAGS {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            pub const REG_SZ: REG_VALUE_TYPE = REG_VALUE_TYPE(1);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct REG_VALUE_TYPE(pub u32);
            pub const RRF_RT_REG_BINARY: REG_ROUTINE_FLAGS = REG_ROUTINE_FLAGS(8);
            pub const RRF_RT_REG_DWORD: REG_ROUTINE_FLAGS = REG_ROUTINE_FLAGS(16);
            pub const RRF_RT_REG_SZ: REG_ROUTINE_FLAGS = REG_ROUTINE_FLAGS(2);
            #[inline]
            pub unsafe fn RegCloseKey(hkey: HKEY) -> super::super::Foundation::WIN32_ERROR {
                windows_core::link!("advapi32.dll" "system" fn RegCloseKey(hkey : HKEY) -> super::super::Foundation::WIN32_ERROR);
                unsafe { RegCloseKey(hkey) }
            }
            #[inline]
            pub unsafe fn RegDeleteKeyValueW<P1, P2>(hkey: HKEY, lpsubkey: P1, lpvaluename: P2) -> super::super::Foundation::WIN32_ERROR
            where
                P1: windows_core::Param<windows_core::PCWSTR>,
                P2: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("advapi32.dll" "system" fn RegDeleteKeyValueW(hkey : HKEY, lpsubkey : windows_core::PCWSTR, lpvaluename : windows_core::PCWSTR) -> super::super::Foundation::WIN32_ERROR);
                unsafe { RegDeleteKeyValueW(hkey, lpsubkey.param().abi(), lpvaluename.param().abi()) }
            }
            #[inline]
            pub unsafe fn RegGetValueW<P1, P2>(hkey: HKEY, lpsubkey: P1, lpvalue: P2, dwflags: REG_ROUTINE_FLAGS, pdwtype: Option<*mut REG_VALUE_TYPE>, pvdata: Option<*mut core::ffi::c_void>, pcbdata: Option<*mut u32>) -> super::super::Foundation::WIN32_ERROR
            where
                P1: windows_core::Param<windows_core::PCWSTR>,
                P2: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("advapi32.dll" "system" fn RegGetValueW(hkey : HKEY, lpsubkey : windows_core::PCWSTR, lpvalue : windows_core::PCWSTR, dwflags : REG_ROUTINE_FLAGS, pdwtype : *mut REG_VALUE_TYPE, pvdata : *mut core::ffi::c_void, pcbdata : *mut u32) -> super::super::Foundation::WIN32_ERROR);
                unsafe { RegGetValueW(hkey, lpsubkey.param().abi(), lpvalue.param().abi(), dwflags, pdwtype.unwrap_or(core::mem::zeroed()) as _, pvdata.unwrap_or(core::mem::zeroed()) as _, pcbdata.unwrap_or(core::mem::zeroed()) as _) }
            }
            #[inline]
            pub unsafe fn RegSetKeyValueW<P1, P2>(hkey: HKEY, lpsubkey: P1, lpvaluename: P2, dwtype: u32, lpdata: Option<*const core::ffi::c_void>, cbdata: u32) -> super::super::Foundation::WIN32_ERROR
            where
                P1: windows_core::Param<windows_core::PCWSTR>,
                P2: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("advapi32.dll" "system" fn RegSetKeyValueW(hkey : HKEY, lpsubkey : windows_core::PCWSTR, lpvaluename : windows_core::PCWSTR, dwtype : u32, lpdata : *const core::ffi::c_void, cbdata : u32) -> super::super::Foundation::WIN32_ERROR);
                unsafe { RegSetKeyValueW(hkey, lpsubkey.param().abi(), lpvaluename.param().abi(), dwtype, lpdata.unwrap_or(core::mem::zeroed()) as _, cbdata) }
            }
        }
        pub mod Threading {
            #[inline]
            pub unsafe fn CreateEventW<P3>(lpeventattributes: Option<*const super::super::Security::SECURITY_ATTRIBUTES>, bmanualreset: bool, binitialstate: bool, lpname: P3) -> windows_core::Result<super::super::Foundation::HANDLE>
            where
                P3: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("kernel32.dll" "system" fn CreateEventW(lpeventattributes : *const super::super::Security::SECURITY_ATTRIBUTES, bmanualreset : windows_core::BOOL, binitialstate : windows_core::BOOL, lpname : windows_core::PCWSTR) -> super::super::Foundation::HANDLE);
                let result__ = unsafe { CreateEventW(lpeventattributes.unwrap_or(core::mem::zeroed()) as _, bmanualreset.into(), binitialstate.into(), lpname.param().abi()) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
            #[inline]
            pub unsafe fn GetCurrentProcess() -> super::super::Foundation::HANDLE {
                windows_core::link!("kernel32.dll" "system" fn GetCurrentProcess() -> super::super::Foundation::HANDLE);
                unsafe { GetCurrentProcess() }
            }
            pub const INFINITE: u32 = 4294967295;
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct IO_COUNTERS {
                pub ReadOperationCount: u64,
                pub WriteOperationCount: u64,
                pub OtherOperationCount: u64,
                pub ReadTransferCount: u64,
                pub WriteTransferCount: u64,
                pub OtherTransferCount: u64,
            }
            #[inline]
            pub unsafe fn OpenProcess(dwdesiredaccess: PROCESS_ACCESS_RIGHTS, binherithandle: bool, dwprocessid: u32) -> windows_core::Result<super::super::Foundation::HANDLE> {
                windows_core::link!("kernel32.dll" "system" fn OpenProcess(dwdesiredaccess : PROCESS_ACCESS_RIGHTS, binherithandle : windows_core::BOOL, dwprocessid : u32) -> super::super::Foundation::HANDLE);
                let result__ = unsafe { OpenProcess(dwdesiredaccess, binherithandle.into(), dwprocessid) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct PROCESS_ACCESS_RIGHTS(pub u32);
            impl PROCESS_ACCESS_RIGHTS {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for PROCESS_ACCESS_RIGHTS {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for PROCESS_ACCESS_RIGHTS {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for PROCESS_ACCESS_RIGHTS {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for PROCESS_ACCESS_RIGHTS {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for PROCESS_ACCESS_RIGHTS {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct PROCESS_NAME_FORMAT(pub u32);
            pub const PROCESS_NAME_WIN32: PROCESS_NAME_FORMAT = PROCESS_NAME_FORMAT(0);
            pub const PROCESS_QUERY_LIMITED_INFORMATION: PROCESS_ACCESS_RIGHTS = PROCESS_ACCESS_RIGHTS(4096);
            #[inline]
            pub unsafe fn QueryFullProcessImageNameW(hprocess: super::super::Foundation::HANDLE, dwflags: PROCESS_NAME_FORMAT, lpexename: windows_core::PWSTR, lpdwsize: *mut u32) -> windows_core::Result<()> {
                windows_core::link!("kernel32.dll" "system" fn QueryFullProcessImageNameW(hprocess : super::super::Foundation::HANDLE, dwflags : PROCESS_NAME_FORMAT, lpexename : windows_core::PWSTR, lpdwsize : *mut u32) -> windows_core::BOOL);
                unsafe { QueryFullProcessImageNameW(hprocess, dwflags, lpexename, lpdwsize as _).ok() }
            }
            #[inline]
            pub unsafe fn SetEvent(hevent: super::super::Foundation::HANDLE) -> windows_core::Result<()> {
                windows_core::link!("kernel32.dll" "system" fn SetEvent(hevent : super::super::Foundation::HANDLE) -> windows_core::BOOL);
                unsafe { SetEvent(hevent).ok() }
            }
            #[inline]
            pub unsafe fn SetProcessWorkingSetSize(hprocess: super::super::Foundation::HANDLE, dwminimumworkingsetsize: usize, dwmaximumworkingsetsize: usize) -> windows_core::Result<()> {
                windows_core::link!("kernel32.dll" "system" fn SetProcessWorkingSetSize(hprocess : super::super::Foundation::HANDLE, dwminimumworkingsetsize : usize, dwmaximumworkingsetsize : usize) -> windows_core::BOOL);
                unsafe { SetProcessWorkingSetSize(hprocess, dwminimumworkingsetsize, dwmaximumworkingsetsize).ok() }
            }
            #[inline]
            pub unsafe fn WaitForMultipleObjects(lphandles: &[super::super::Foundation::HANDLE], bwaitall: bool, dwmilliseconds: u32) -> super::super::Foundation::WAIT_EVENT {
                windows_core::link!("kernel32.dll" "system" fn WaitForMultipleObjects(ncount : u32, lphandles : *const super::super::Foundation::HANDLE, bwaitall : windows_core::BOOL, dwmilliseconds : u32) -> super::super::Foundation::WAIT_EVENT);
                unsafe { WaitForMultipleObjects(lphandles.len().try_into().unwrap(), core::mem::transmute(lphandles.as_ptr()), bwaitall.into(), dwmilliseconds) }
            }
        }
        pub mod Time {
            #[inline]
            pub unsafe fn FileTimeToSystemTime(lpfiletime: *const super::super::Foundation::FILETIME, lpsystemtime: *mut super::super::Foundation::SYSTEMTIME) -> windows_core::Result<()> {
                windows_core::link!("kernel32.dll" "system" fn FileTimeToSystemTime(lpfiletime : *const super::super::Foundation::FILETIME, lpsystemtime : *mut super::super::Foundation::SYSTEMTIME) -> windows_core::BOOL);
                unsafe { FileTimeToSystemTime(lpfiletime, lpsystemtime as _).ok() }
            }
            #[inline]
            pub unsafe fn SystemTimeToTzSpecificLocalTime(lptimezoneinformation: Option<*const TIME_ZONE_INFORMATION>, lpuniversaltime: *const super::super::Foundation::SYSTEMTIME, lplocaltime: *mut super::super::Foundation::SYSTEMTIME) -> windows_core::Result<()> {
                windows_core::link!("kernel32.dll" "system" fn SystemTimeToTzSpecificLocalTime(lptimezoneinformation : *const TIME_ZONE_INFORMATION, lpuniversaltime : *const super::super::Foundation::SYSTEMTIME, lplocaltime : *mut super::super::Foundation::SYSTEMTIME) -> windows_core::BOOL);
                unsafe { SystemTimeToTzSpecificLocalTime(lptimezoneinformation.unwrap_or(core::mem::zeroed()) as _, lpuniversaltime, lplocaltime as _).ok() }
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Eq, PartialEq)]
            pub struct TIME_ZONE_INFORMATION {
                pub Bias: i32,
                pub StandardName: [u16; 32],
                pub StandardDate: super::super::Foundation::SYSTEMTIME,
                pub StandardBias: i32,
                pub DaylightName: [u16; 32],
                pub DaylightDate: super::super::Foundation::SYSTEMTIME,
                pub DaylightBias: i32,
            }
            impl Default for TIME_ZONE_INFORMATION {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
        }
        pub mod WinRT {
            pub const RO_INIT_MULTITHREADED: RO_INIT_TYPE = RO_INIT_TYPE(1);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct RO_INIT_TYPE(pub i32);
            #[inline]
            pub unsafe fn RoInitialize(inittype: RO_INIT_TYPE) -> windows_core::Result<()> {
                windows_core::link!("api-ms-win-core-winrt-l1-1-0.dll" "system" fn RoInitialize(inittype : RO_INIT_TYPE) -> windows_core::HRESULT);
                unsafe { RoInitialize(inittype).ok() }
            }
        }
    }
    pub mod UI {
        pub mod Accessibility {
            pub const CUIAutomation8: windows_core::GUID = windows_core::GUID::from_u128(0xe22ad333_b25f_460c_83d0_0581107395c9);
            pub const HCF_HIGHCONTRASTON: HIGHCONTRASTW_FLAGS = HIGHCONTRASTW_FLAGS(1);
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct HIGHCONTRASTW {
                pub cbSize: u32,
                pub dwFlags: HIGHCONTRASTW_FLAGS,
                pub lpszDefaultScheme: windows_core::PWSTR,
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct HIGHCONTRASTW_FLAGS(pub u32);
            impl HIGHCONTRASTW_FLAGS {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for HIGHCONTRASTW_FLAGS {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for HIGHCONTRASTW_FLAGS {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for HIGHCONTRASTW_FLAGS {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for HIGHCONTRASTW_FLAGS {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for HIGHCONTRASTW_FLAGS {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            windows_core::imp::define_interface!(IUIAutomation, IUIAutomation_Vtbl, 0x30cbe57d_d9d0_452a_ab13_7ac5ac4825ee);
            windows_core::imp::interface_hierarchy!(IUIAutomation, windows_core::IUnknown);
            impl IUIAutomation {
                pub unsafe fn GetFocusedElement(&self) -> windows_core::Result<IUIAutomationElement> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GetFocusedElement)(windows_core::Interface::as_raw(self), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub unsafe fn ControlViewWalker(&self) -> windows_core::Result<IUIAutomationTreeWalker> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ControlViewWalker)(windows_core::Interface::as_raw(self), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            impl windows_core::RuntimeName for IUIAutomation {}
            windows_core::imp::define_interface!(IUIAutomation2, IUIAutomation2_Vtbl, 0x34723aff_0c9d_49d0_9896_7ab52df8cd8a);
            impl core::ops::Deref for IUIAutomation2 {
                type Target = IUIAutomation;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            windows_core::imp::interface_hierarchy!(IUIAutomation2, windows_core::IUnknown, IUIAutomation);
            impl IUIAutomation2 {
                pub unsafe fn SetConnectionTimeout(&self, timeout: u32) -> windows_core::Result<()> {
                    unsafe { (windows_core::Interface::vtable(self).SetConnectionTimeout)(windows_core::Interface::as_raw(self), timeout).ok() }
                }
                pub unsafe fn SetTransactionTimeout(&self, timeout: u32) -> windows_core::Result<()> {
                    unsafe { (windows_core::Interface::vtable(self).SetTransactionTimeout)(windows_core::Interface::as_raw(self), timeout).ok() }
                }
            }
            impl windows_core::RuntimeName for IUIAutomation2 {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IUIAutomation2_Vtbl {
                pub base__: IUIAutomation_Vtbl,
                AutoSetFocus: usize,
                SetAutoSetFocus: usize,
                ConnectionTimeout: usize,
                pub SetConnectionTimeout: unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
                TransactionTimeout: usize,
                pub SetTransactionTimeout: unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
            }
            windows_core::imp::define_interface!(IUIAutomationElement, IUIAutomationElement_Vtbl, 0xd22108aa_8ac5_49a5_837b_37bbb3d7591e);
            windows_core::imp::interface_hierarchy!(IUIAutomationElement, windows_core::IUnknown);
            impl IUIAutomationElement {
                pub unsafe fn SetFocus(&self) -> windows_core::Result<()> {
                    unsafe { (windows_core::Interface::vtable(self).SetFocus)(windows_core::Interface::as_raw(self)).ok() }
                }
                pub unsafe fn GetCurrentPatternAs<T>(&self, patternid: UIA_PATTERN_ID) -> windows_core::Result<T>
                where
                    T: windows_core::Interface,
                {
                    let mut result__ = core::ptr::null_mut();
                    unsafe { (windows_core::Interface::vtable(self).GetCurrentPatternAs)(windows_core::Interface::as_raw(self), patternid, &T::IID, &mut result__).and_then(|| windows_core::imp::from_abi(result__)) }
                }
                pub unsafe fn CurrentIsPassword(&self) -> windows_core::Result<windows_core::BOOL> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CurrentIsPassword)(windows_core::Interface::as_raw(self), &mut result__).map(|| result__)
                    }
                }
            }
            impl windows_core::RuntimeName for IUIAutomationElement {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IUIAutomationElement_Vtbl {
                pub base__: windows_core::IUnknown_Vtbl,
                pub SetFocus: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
                GetRuntimeId: usize,
                FindFirst: usize,
                FindAll: usize,
                FindFirstBuildCache: usize,
                FindAllBuildCache: usize,
                BuildUpdatedCache: usize,
                GetCurrentPropertyValue: usize,
                GetCurrentPropertyValueEx: usize,
                GetCachedPropertyValue: usize,
                GetCachedPropertyValueEx: usize,
                pub GetCurrentPatternAs: unsafe extern "system" fn(*mut core::ffi::c_void, UIA_PATTERN_ID, *const windows_core::GUID, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
                GetCachedPatternAs: usize,
                GetCurrentPattern: usize,
                GetCachedPattern: usize,
                GetCachedParent: usize,
                GetCachedChildren: usize,
                CurrentProcessId: usize,
                CurrentControlType: usize,
                CurrentLocalizedControlType: usize,
                CurrentName: usize,
                CurrentAcceleratorKey: usize,
                CurrentAccessKey: usize,
                CurrentHasKeyboardFocus: usize,
                CurrentIsKeyboardFocusable: usize,
                CurrentIsEnabled: usize,
                CurrentAutomationId: usize,
                CurrentClassName: usize,
                CurrentHelpText: usize,
                CurrentCulture: usize,
                CurrentIsControlElement: usize,
                CurrentIsContentElement: usize,
                pub CurrentIsPassword: unsafe extern "system" fn(*mut core::ffi::c_void, *mut windows_core::BOOL) -> windows_core::HRESULT,
                CurrentNativeWindowHandle: usize,
                CurrentItemType: usize,
                CurrentIsOffscreen: usize,
                CurrentOrientation: usize,
                CurrentFrameworkId: usize,
                CurrentIsRequiredForForm: usize,
                CurrentItemStatus: usize,
                CurrentBoundingRectangle: usize,
                CurrentLabeledBy: usize,
                CurrentAriaRole: usize,
                CurrentAriaProperties: usize,
                CurrentIsDataValidForForm: usize,
                CurrentControllerFor: usize,
                CurrentDescribedBy: usize,
                CurrentFlowsTo: usize,
                CurrentProviderDescription: usize,
                CachedProcessId: usize,
                CachedControlType: usize,
                CachedLocalizedControlType: usize,
                CachedName: usize,
                CachedAcceleratorKey: usize,
                CachedAccessKey: usize,
                CachedHasKeyboardFocus: usize,
                CachedIsKeyboardFocusable: usize,
                CachedIsEnabled: usize,
                CachedAutomationId: usize,
                CachedClassName: usize,
                CachedHelpText: usize,
                CachedCulture: usize,
                CachedIsControlElement: usize,
                CachedIsContentElement: usize,
                CachedIsPassword: usize,
                CachedNativeWindowHandle: usize,
                CachedItemType: usize,
                CachedIsOffscreen: usize,
                CachedOrientation: usize,
                CachedFrameworkId: usize,
                CachedIsRequiredForForm: usize,
                CachedItemStatus: usize,
                CachedBoundingRectangle: usize,
                CachedLabeledBy: usize,
                CachedAriaRole: usize,
                CachedAriaProperties: usize,
                CachedIsDataValidForForm: usize,
                CachedControllerFor: usize,
                CachedDescribedBy: usize,
                CachedFlowsTo: usize,
                CachedProviderDescription: usize,
                GetClickablePoint: usize,
            }
            windows_core::imp::define_interface!(IUIAutomationTextPattern, IUIAutomationTextPattern_Vtbl, 0x32eba289_3583_42c9_9c59_3b6d9a1e9b6a);
            windows_core::imp::interface_hierarchy!(IUIAutomationTextPattern, windows_core::IUnknown);
            impl IUIAutomationTextPattern {
                pub unsafe fn GetSelection(&self) -> windows_core::Result<IUIAutomationTextRangeArray> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GetSelection)(windows_core::Interface::as_raw(self), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            impl windows_core::RuntimeName for IUIAutomationTextPattern {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IUIAutomationTextPattern_Vtbl {
                pub base__: windows_core::IUnknown_Vtbl,
                RangeFromPoint: usize,
                RangeFromChild: usize,
                pub GetSelection: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
                GetVisibleRanges: usize,
                DocumentRange: usize,
                SupportedTextSelection: usize,
            }
            windows_core::imp::define_interface!(IUIAutomationTextRange, IUIAutomationTextRange_Vtbl, 0xa543cc6a_f4ae_494b_8239_c814481187a8);
            windows_core::imp::interface_hierarchy!(IUIAutomationTextRange, windows_core::IUnknown);
            impl IUIAutomationTextRange {
                pub unsafe fn Clone(&self) -> windows_core::Result<Self> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Clone)(windows_core::Interface::as_raw(self), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub unsafe fn GetText(&self, maxlength: i32) -> windows_core::Result<windows_core::BSTR> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GetText)(windows_core::Interface::as_raw(self), maxlength, &mut result__).map(|| core::mem::transmute(result__))
                    }
                }
                pub unsafe fn Move(&self, unit: TextUnit, count: i32) -> windows_core::Result<i32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Move)(windows_core::Interface::as_raw(self), unit, count, &mut result__).map(|| result__)
                    }
                }
                pub unsafe fn Select(&self) -> windows_core::Result<()> {
                    unsafe { (windows_core::Interface::vtable(self).Select)(windows_core::Interface::as_raw(self)).ok() }
                }
            }
            impl windows_core::RuntimeName for IUIAutomationTextRange {}
            windows_core::imp::define_interface!(IUIAutomationTextRangeArray, IUIAutomationTextRangeArray_Vtbl, 0xce4ae76a_e717_4c98_81ea_47371d028eb6);
            windows_core::imp::interface_hierarchy!(IUIAutomationTextRangeArray, windows_core::IUnknown);
            impl IUIAutomationTextRangeArray {
                pub unsafe fn Length(&self) -> windows_core::Result<i32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Length)(windows_core::Interface::as_raw(self), &mut result__).map(|| result__)
                    }
                }
                pub unsafe fn GetElement(&self, index: i32) -> windows_core::Result<IUIAutomationTextRange> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GetElement)(windows_core::Interface::as_raw(self), index, &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            impl windows_core::RuntimeName for IUIAutomationTextRangeArray {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IUIAutomationTextRangeArray_Vtbl {
                pub base__: windows_core::IUnknown_Vtbl,
                pub Length: unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
                pub GetElement: unsafe extern "system" fn(*mut core::ffi::c_void, i32, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            }
            #[repr(C)]
            #[doc(hidden)]
            pub struct IUIAutomationTextRange_Vtbl {
                pub base__: windows_core::IUnknown_Vtbl,
                pub Clone: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
                Compare: usize,
                CompareEndpoints: usize,
                ExpandToEnclosingUnit: usize,
                FindAttribute: usize,
                FindText: usize,
                GetAttributeValue: usize,
                GetBoundingRectangles: usize,
                GetEnclosingElement: usize,
                pub GetText: unsafe extern "system" fn(*mut core::ffi::c_void, i32, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub Move: unsafe extern "system" fn(*mut core::ffi::c_void, TextUnit, i32, *mut i32) -> windows_core::HRESULT,
                MoveEndpointByUnit: usize,
                MoveEndpointByRange: usize,
                pub Select: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
                AddToSelection: usize,
                RemoveFromSelection: usize,
                ScrollIntoView: usize,
                GetChildren: usize,
            }
            windows_core::imp::define_interface!(IUIAutomationTreeWalker, IUIAutomationTreeWalker_Vtbl, 0x4042c624_389c_4afc_a630_9df854a541fc);
            windows_core::imp::interface_hierarchy!(IUIAutomationTreeWalker, windows_core::IUnknown);
            impl IUIAutomationTreeWalker {
                pub unsafe fn GetParentElement<P0>(&self, element: P0) -> windows_core::Result<IUIAutomationElement>
                where
                    P0: windows_core::Param<IUIAutomationElement>,
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GetParentElement)(windows_core::Interface::as_raw(self), element.param().abi(), &mut result__).and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            impl windows_core::RuntimeName for IUIAutomationTreeWalker {}
            #[repr(C)]
            #[doc(hidden)]
            pub struct IUIAutomationTreeWalker_Vtbl {
                pub base__: windows_core::IUnknown_Vtbl,
                pub GetParentElement: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
                GetFirstChildElement: usize,
                GetLastChildElement: usize,
                GetNextSiblingElement: usize,
                GetPreviousSiblingElement: usize,
                NormalizeElement: usize,
                GetParentElementBuildCache: usize,
                GetFirstChildElementBuildCache: usize,
                GetLastChildElementBuildCache: usize,
                GetNextSiblingElementBuildCache: usize,
                GetPreviousSiblingElementBuildCache: usize,
                NormalizeElementBuildCache: usize,
                Condition: usize,
            }
            #[repr(C)]
            #[doc(hidden)]
            pub struct IUIAutomation_Vtbl {
                pub base__: windows_core::IUnknown_Vtbl,
                CompareElements: usize,
                CompareRuntimeIds: usize,
                GetRootElement: usize,
                ElementFromHandle: usize,
                ElementFromPoint: usize,
                pub GetFocusedElement: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
                GetRootElementBuildCache: usize,
                ElementFromHandleBuildCache: usize,
                ElementFromPointBuildCache: usize,
                GetFocusedElementBuildCache: usize,
                CreateTreeWalker: usize,
                pub ControlViewWalker: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
                ContentViewWalker: usize,
                RawViewWalker: usize,
                RawViewCondition: usize,
                ControlViewCondition: usize,
                ContentViewCondition: usize,
                CreateCacheRequest: usize,
                CreateTrueCondition: usize,
                CreateFalseCondition: usize,
                CreatePropertyCondition: usize,
                CreatePropertyConditionEx: usize,
                CreateAndCondition: usize,
                CreateAndConditionFromArray: usize,
                CreateAndConditionFromNativeArray: usize,
                CreateOrCondition: usize,
                CreateOrConditionFromArray: usize,
                CreateOrConditionFromNativeArray: usize,
                CreateNotCondition: usize,
                AddAutomationEventHandler: usize,
                RemoveAutomationEventHandler: usize,
                AddPropertyChangedEventHandlerNativeArray: usize,
                AddPropertyChangedEventHandler: usize,
                RemovePropertyChangedEventHandler: usize,
                AddStructureChangedEventHandler: usize,
                RemoveStructureChangedEventHandler: usize,
                AddFocusChangedEventHandler: usize,
                RemoveFocusChangedEventHandler: usize,
                RemoveAllEventHandlers: usize,
                IntNativeArrayToSafeArray: usize,
                IntSafeArrayToNativeArray: usize,
                RectToVariant: usize,
                VariantToRect: usize,
                SafeArrayToRectNativeArray: usize,
                CreateProxyFactoryEntry: usize,
                ProxyFactoryMapping: usize,
                GetPropertyProgrammaticName: usize,
                GetPatternProgrammaticName: usize,
                PollForPotentialSupportedPatterns: usize,
                PollForPotentialSupportedProperties: usize,
                CheckNotSupported: usize,
                ReservedNotSupportedValue: usize,
                ReservedMixedAttributeValue: usize,
                ElementFromIAccessible: usize,
                ElementFromIAccessibleBuildCache: usize,
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct LiveSetting(pub i32);
            pub const Off: LiveSetting = LiveSetting(0);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct SupportedTextSelection(pub i32);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct TextUnit(pub i32);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct UIA_PATTERN_ID(pub i32);
            pub const UIA_TextPatternId: UIA_PATTERN_ID = UIA_PATTERN_ID(10014);
        }
        pub mod Controls {
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct MARGINS {
                pub cxLeftWidth: i32,
                pub cxRightWidth: i32,
                pub cyTopHeight: i32,
                pub cyBottomHeight: i32,
            }
            pub const WM_MOUSELEAVE: u32 = 675;
            pub mod Dialogs {
                #[inline]
                pub unsafe fn GetOpenFileNameW(param0: *mut OPENFILENAMEW) -> windows_core::BOOL {
                    windows_core::link!("comdlg32.dll" "system" fn GetOpenFileNameW(param0 : *mut OPENFILENAMEW) -> windows_core::BOOL);
                    unsafe { GetOpenFileNameW(param0 as _) }
                }
                #[inline]
                pub unsafe fn GetSaveFileNameW(param0: *mut OPENFILENAMEW) -> windows_core::BOOL {
                    windows_core::link!("comdlg32.dll" "system" fn GetSaveFileNameW(param0 : *mut OPENFILENAMEW) -> windows_core::BOOL);
                    unsafe { GetSaveFileNameW(param0 as _) }
                }
                pub type LPOFNHOOKPROC = Option<unsafe extern "system" fn(param0: super::super::super::Foundation::HWND, param1: u32, param2: super::super::super::Foundation::WPARAM, param3: super::super::super::Foundation::LPARAM) -> usize>;
                pub const OFN_EXPLORER: OPEN_FILENAME_FLAGS = OPEN_FILENAME_FLAGS(524288);
                pub const OFN_FILEMUSTEXIST: OPEN_FILENAME_FLAGS = OPEN_FILENAME_FLAGS(4096);
                pub const OFN_NOCHANGEDIR: OPEN_FILENAME_FLAGS = OPEN_FILENAME_FLAGS(8);
                pub const OFN_OVERWRITEPROMPT: OPEN_FILENAME_FLAGS = OPEN_FILENAME_FLAGS(2);
                #[repr(C, packed(1))]
                #[cfg(target_arch = "x86")]
                #[derive(Clone, Copy)]
                pub struct OPENFILENAMEW {
                    pub lStructSize: u32,
                    pub hwndOwner: super::super::super::Foundation::HWND,
                    pub hInstance: super::super::super::Foundation::HINSTANCE,
                    pub lpstrFilter: windows_core::PCWSTR,
                    pub lpstrCustomFilter: windows_core::PWSTR,
                    pub nMaxCustFilter: u32,
                    pub nFilterIndex: u32,
                    pub lpstrFile: windows_core::PWSTR,
                    pub nMaxFile: u32,
                    pub lpstrFileTitle: windows_core::PWSTR,
                    pub nMaxFileTitle: u32,
                    pub lpstrInitialDir: windows_core::PCWSTR,
                    pub lpstrTitle: windows_core::PCWSTR,
                    pub Flags: OPEN_FILENAME_FLAGS,
                    pub nFileOffset: u16,
                    pub nFileExtension: u16,
                    pub lpstrDefExt: windows_core::PCWSTR,
                    pub lCustData: super::super::super::Foundation::LPARAM,
                    pub lpfnHook: LPOFNHOOKPROC,
                    pub lpTemplateName: windows_core::PCWSTR,
                    pub pvReserved: *mut core::ffi::c_void,
                    pub dwReserved: u32,
                    pub FlagsEx: OPEN_FILENAME_FLAGS_EX,
                }
                #[cfg(target_arch = "x86")]
                impl Default for OPENFILENAMEW {
                    fn default() -> Self {
                        unsafe { core::mem::zeroed() }
                    }
                }
                #[repr(C)]
                #[cfg(any(target_arch = "aarch64", target_arch = "arm64ec", target_arch = "x86_64"))]
                #[derive(Clone, Copy, Debug)]
                pub struct OPENFILENAMEW {
                    pub lStructSize: u32,
                    pub hwndOwner: super::super::super::Foundation::HWND,
                    pub hInstance: super::super::super::Foundation::HINSTANCE,
                    pub lpstrFilter: windows_core::PCWSTR,
                    pub lpstrCustomFilter: windows_core::PWSTR,
                    pub nMaxCustFilter: u32,
                    pub nFilterIndex: u32,
                    pub lpstrFile: windows_core::PWSTR,
                    pub nMaxFile: u32,
                    pub lpstrFileTitle: windows_core::PWSTR,
                    pub nMaxFileTitle: u32,
                    pub lpstrInitialDir: windows_core::PCWSTR,
                    pub lpstrTitle: windows_core::PCWSTR,
                    pub Flags: OPEN_FILENAME_FLAGS,
                    pub nFileOffset: u16,
                    pub nFileExtension: u16,
                    pub lpstrDefExt: windows_core::PCWSTR,
                    pub lCustData: super::super::super::Foundation::LPARAM,
                    pub lpfnHook: LPOFNHOOKPROC,
                    pub lpTemplateName: windows_core::PCWSTR,
                    pub pvReserved: *mut core::ffi::c_void,
                    pub dwReserved: u32,
                    pub FlagsEx: OPEN_FILENAME_FLAGS_EX,
                }
                #[cfg(any(target_arch = "aarch64", target_arch = "arm64ec", target_arch = "x86_64"))]
                impl Default for OPENFILENAMEW {
                    fn default() -> Self {
                        unsafe { core::mem::zeroed() }
                    }
                }
                #[repr(transparent)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct OPEN_FILENAME_FLAGS(pub u32);
                impl OPEN_FILENAME_FLAGS {
                    pub const fn contains(&self, other: Self) -> bool {
                        self.0 & other.0 == other.0
                    }
                }
                impl core::ops::BitOr for OPEN_FILENAME_FLAGS {
                    type Output = Self;
                    fn bitor(self, other: Self) -> Self {
                        Self(self.0 | other.0)
                    }
                }
                impl core::ops::BitAnd for OPEN_FILENAME_FLAGS {
                    type Output = Self;
                    fn bitand(self, other: Self) -> Self {
                        Self(self.0 & other.0)
                    }
                }
                impl core::ops::BitOrAssign for OPEN_FILENAME_FLAGS {
                    fn bitor_assign(&mut self, other: Self) {
                        self.0.bitor_assign(other.0);
                    }
                }
                impl core::ops::BitAndAssign for OPEN_FILENAME_FLAGS {
                    fn bitand_assign(&mut self, other: Self) {
                        self.0.bitand_assign(other.0);
                    }
                }
                impl core::ops::Not for OPEN_FILENAME_FLAGS {
                    type Output = Self;
                    fn not(self) -> Self {
                        Self(self.0.not())
                    }
                }
                #[repr(transparent)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct OPEN_FILENAME_FLAGS_EX(pub u32);
                impl OPEN_FILENAME_FLAGS_EX {
                    pub const fn contains(&self, other: Self) -> bool {
                        self.0 & other.0 == other.0
                    }
                }
                impl core::ops::BitOr for OPEN_FILENAME_FLAGS_EX {
                    type Output = Self;
                    fn bitor(self, other: Self) -> Self {
                        Self(self.0 | other.0)
                    }
                }
                impl core::ops::BitAnd for OPEN_FILENAME_FLAGS_EX {
                    type Output = Self;
                    fn bitand(self, other: Self) -> Self {
                        Self(self.0 & other.0)
                    }
                }
                impl core::ops::BitOrAssign for OPEN_FILENAME_FLAGS_EX {
                    fn bitor_assign(&mut self, other: Self) {
                        self.0.bitor_assign(other.0);
                    }
                }
                impl core::ops::BitAndAssign for OPEN_FILENAME_FLAGS_EX {
                    fn bitand_assign(&mut self, other: Self) {
                        self.0.bitand_assign(other.0);
                    }
                }
                impl core::ops::Not for OPEN_FILENAME_FLAGS_EX {
                    type Output = Self;
                    fn not(self) -> Self {
                        Self(self.0.not())
                    }
                }
            }
        }
        pub mod HiDpi {
            #[inline]
            pub unsafe fn GetDpiForMonitor(hmonitor: super::super::Graphics::Gdi::HMONITOR, dpitype: MONITOR_DPI_TYPE, dpix: *mut u32, dpiy: *mut u32) -> windows_core::Result<()> {
                windows_core::link!("api-ms-win-shcore-scaling-l1-1-1.dll" "system" fn GetDpiForMonitor(hmonitor : super::super::Graphics::Gdi::HMONITOR, dpitype : MONITOR_DPI_TYPE, dpix : *mut u32, dpiy : *mut u32) -> windows_core::HRESULT);
                unsafe { GetDpiForMonitor(hmonitor, dpitype, dpix as _, dpiy as _).ok() }
            }
            pub const MDT_EFFECTIVE_DPI: MONITOR_DPI_TYPE = MONITOR_DPI_TYPE(0);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct MONITOR_DPI_TYPE(pub i32);
        }
        pub mod Input {
            #[inline]
            pub unsafe fn GetRawInputData(hrawinput: HRAWINPUT, uicommand: RAW_INPUT_DATA_COMMAND_FLAGS, pdata: Option<*mut core::ffi::c_void>, pcbsize: *mut u32, cbsizeheader: u32) -> u32 {
                windows_core::link!("user32.dll" "system" fn GetRawInputData(hrawinput : HRAWINPUT, uicommand : RAW_INPUT_DATA_COMMAND_FLAGS, pdata : *mut core::ffi::c_void, pcbsize : *mut u32, cbsizeheader : u32) -> u32);
                unsafe { GetRawInputData(hrawinput, uicommand, pdata.unwrap_or(core::mem::zeroed()) as _, pcbsize as _, cbsizeheader) }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub struct HRAWINPUT(pub *mut core::ffi::c_void);
            impl Default for HRAWINPUT {
                fn default() -> Self {
                    Self(core::ptr::null_mut())
                }
            }
            impl HRAWINPUT {
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1 as _ || self.0 == 0 as _
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct MOUSE_STATE(pub u16);
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Eq, PartialEq)]
            pub struct RAWHID {
                pub dwSizeHid: u32,
                pub dwCount: u32,
                pub bRawData: [u8; 1],
            }
            impl Default for RAWHID {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy)]
            pub struct RAWINPUT {
                pub header: RAWINPUTHEADER,
                pub data: RAWINPUT_0,
            }
            impl Default for RAWINPUT {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct RAWINPUTDEVICE {
                pub usUsagePage: u16,
                pub usUsage: u16,
                pub dwFlags: RAWINPUTDEVICE_FLAGS,
                pub hwndTarget: super::super::Foundation::HWND,
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct RAWINPUTDEVICE_FLAGS(pub u32);
            impl RAWINPUTDEVICE_FLAGS {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for RAWINPUTDEVICE_FLAGS {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for RAWINPUTDEVICE_FLAGS {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for RAWINPUTDEVICE_FLAGS {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for RAWINPUTDEVICE_FLAGS {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for RAWINPUTDEVICE_FLAGS {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct RAWINPUTHEADER {
                pub dwType: u32,
                pub dwSize: u32,
                pub hDevice: super::super::Foundation::HANDLE,
                pub wParam: super::super::Foundation::WPARAM,
            }
            #[repr(C)]
            #[derive(Clone, Copy)]
            pub union RAWINPUT_0 {
                pub mouse: RAWMOUSE,
                pub keyboard: RAWKEYBOARD,
                pub hid: RAWHID,
            }
            impl Default for RAWINPUT_0 {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct RAWKEYBOARD {
                pub MakeCode: u16,
                pub Flags: u16,
                pub Reserved: u16,
                pub VKey: u16,
                pub Message: u32,
                pub ExtraInformation: u32,
            }
            #[repr(C)]
            #[derive(Clone, Copy)]
            pub struct RAWMOUSE {
                pub usFlags: MOUSE_STATE,
                pub Anonymous: RAWMOUSE_0,
                pub ulRawButtons: u32,
                pub lLastX: i32,
                pub lLastY: i32,
                pub ulExtraInformation: u32,
            }
            impl Default for RAWMOUSE {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy)]
            pub union RAWMOUSE_0 {
                pub ulButtons: u32,
                pub Anonymous: RAWMOUSE_0_0,
            }
            impl Default for RAWMOUSE_0 {
                fn default() -> Self {
                    unsafe { core::mem::zeroed() }
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct RAWMOUSE_0_0 {
                pub usButtonFlags: u16,
                pub usButtonData: u16,
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct RAW_INPUT_DATA_COMMAND_FLAGS(pub u32);
            pub const RIDEV_INPUTSINK: RAWINPUTDEVICE_FLAGS = RAWINPUTDEVICE_FLAGS(256);
            pub const RID_INPUT: RAW_INPUT_DATA_COMMAND_FLAGS = RAW_INPUT_DATA_COMMAND_FLAGS(268435459);
            #[inline]
            pub unsafe fn RegisterRawInputDevices(prawinputdevices: &[RAWINPUTDEVICE], cbsize: u32) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn RegisterRawInputDevices(prawinputdevices : *const RAWINPUTDEVICE, uinumdevices : u32, cbsize : u32) -> windows_core::BOOL);
                unsafe { RegisterRawInputDevices(core::mem::transmute(prawinputdevices.as_ptr()), prawinputdevices.len().try_into().unwrap(), cbsize).ok() }
            }
            pub mod Ime {
                #[repr(C)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct CANDIDATEFORM {
                    pub dwIndex: u32,
                    pub dwStyle: u32,
                    pub ptCurrentPos: super::super::super::Foundation::POINT,
                    pub rcArea: super::super::super::Foundation::RECT,
                }
                pub const CFS_EXCLUDE: u32 = 128;
                pub const CFS_POINT: u32 = 2;
                #[repr(C)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct COMPOSITIONFORM {
                    pub dwStyle: u32,
                    pub ptCurrentPos: super::super::super::Foundation::POINT,
                    pub rcArea: super::super::super::Foundation::RECT,
                }
                pub const GCS_COMPSTR: IME_COMPOSITION_STRING = IME_COMPOSITION_STRING(8);
                pub const GCS_CURSORPOS: IME_COMPOSITION_STRING = IME_COMPOSITION_STRING(128);
                pub const GCS_RESULTSTR: IME_COMPOSITION_STRING = IME_COMPOSITION_STRING(2048);
                #[repr(transparent)]
                #[derive(Clone, Copy, Debug, PartialEq, Eq)]
                pub struct HIMC(pub *mut core::ffi::c_void);
                impl Default for HIMC {
                    fn default() -> Self {
                        Self(core::ptr::null_mut())
                    }
                }
                impl HIMC {
                    pub fn is_invalid(&self) -> bool {
                        self.0 == -1 as _ || self.0 == 0 as _
                    }
                }
                impl windows_core::Free for HIMC {
                    #[inline]
                    unsafe fn free(&mut self) {
                        if !self.is_invalid() {
                            windows_core::link!("imm32.dll" "system" fn ImmDestroyContext(param0 : *mut core::ffi::c_void) -> i32);
                            unsafe {
                                ImmDestroyContext(self.0);
                            }
                        }
                    }
                }
                #[repr(transparent)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct IME_COMPOSITION_STRING(pub u32);
                impl IME_COMPOSITION_STRING {
                    pub const fn contains(&self, other: Self) -> bool {
                        self.0 & other.0 == other.0
                    }
                }
                impl core::ops::BitOr for IME_COMPOSITION_STRING {
                    type Output = Self;
                    fn bitor(self, other: Self) -> Self {
                        Self(self.0 | other.0)
                    }
                }
                impl core::ops::BitAnd for IME_COMPOSITION_STRING {
                    type Output = Self;
                    fn bitand(self, other: Self) -> Self {
                        Self(self.0 & other.0)
                    }
                }
                impl core::ops::BitOrAssign for IME_COMPOSITION_STRING {
                    fn bitor_assign(&mut self, other: Self) {
                        self.0.bitor_assign(other.0);
                    }
                }
                impl core::ops::BitAndAssign for IME_COMPOSITION_STRING {
                    fn bitand_assign(&mut self, other: Self) {
                        self.0.bitand_assign(other.0);
                    }
                }
                impl core::ops::Not for IME_COMPOSITION_STRING {
                    type Output = Self;
                    fn not(self) -> Self {
                        Self(self.0.not())
                    }
                }
                pub const ISC_SHOWUICOMPOSITIONWINDOW: u32 = 2147483648;
                #[inline]
                pub unsafe fn ImmDestroyContext(param0: HIMC) -> windows_core::BOOL {
                    windows_core::link!("imm32.dll" "system" fn ImmDestroyContext(param0 : HIMC) -> windows_core::BOOL);
                    unsafe { ImmDestroyContext(param0) }
                }
                #[inline]
                pub unsafe fn ImmGetCompositionStringW(param0: HIMC, param1: IME_COMPOSITION_STRING, lpbuf: Option<*mut core::ffi::c_void>, dwbuflen: u32) -> i32 {
                    windows_core::link!("imm32.dll" "system" fn ImmGetCompositionStringW(param0 : HIMC, param1 : IME_COMPOSITION_STRING, lpbuf : *mut core::ffi::c_void, dwbuflen : u32) -> i32);
                    unsafe { ImmGetCompositionStringW(param0, param1, lpbuf.unwrap_or(core::mem::zeroed()) as _, dwbuflen) }
                }
                #[inline]
                pub unsafe fn ImmGetContext(param0: super::super::super::Foundation::HWND) -> HIMC {
                    windows_core::link!("imm32.dll" "system" fn ImmGetContext(param0 : super::super::super::Foundation::HWND) -> HIMC);
                    unsafe { ImmGetContext(param0) }
                }
                #[inline]
                pub unsafe fn ImmReleaseContext(param0: super::super::super::Foundation::HWND, param1: HIMC) -> windows_core::BOOL {
                    windows_core::link!("imm32.dll" "system" fn ImmReleaseContext(param0 : super::super::super::Foundation::HWND, param1 : HIMC) -> windows_core::BOOL);
                    unsafe { ImmReleaseContext(param0, param1) }
                }
                #[inline]
                pub unsafe fn ImmSetCandidateWindow(param0: HIMC, lpcandidate: *const CANDIDATEFORM) -> windows_core::BOOL {
                    windows_core::link!("imm32.dll" "system" fn ImmSetCandidateWindow(param0 : HIMC, lpcandidate : *const CANDIDATEFORM) -> windows_core::BOOL);
                    unsafe { ImmSetCandidateWindow(param0, lpcandidate) }
                }
                #[inline]
                pub unsafe fn ImmSetCompositionWindow(param0: HIMC, lpcompform: *const COMPOSITIONFORM) -> windows_core::BOOL {
                    windows_core::link!("imm32.dll" "system" fn ImmSetCompositionWindow(param0 : HIMC, lpcompform : *const COMPOSITIONFORM) -> windows_core::BOOL);
                    unsafe { ImmSetCompositionWindow(param0, lpcompform) }
                }
            }
            pub mod KeyboardAndMouse {
                #[inline]
                pub unsafe fn GetAsyncKeyState(vkey: i32) -> i16 {
                    windows_core::link!("user32.dll" "system" fn GetAsyncKeyState(vkey : i32) -> i16);
                    unsafe { GetAsyncKeyState(vkey) }
                }
                #[inline]
                pub unsafe fn GetDoubleClickTime() -> u32 {
                    windows_core::link!("user32.dll" "system" fn GetDoubleClickTime() -> u32);
                    unsafe { GetDoubleClickTime() }
                }
                #[inline]
                pub unsafe fn GetKeyState(nvirtkey: i32) -> i16 {
                    windows_core::link!("user32.dll" "system" fn GetKeyState(nvirtkey : i32) -> i16);
                    unsafe { GetKeyState(nvirtkey) }
                }
                #[repr(C)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct HARDWAREINPUT {
                    pub uMsg: u32,
                    pub wParamL: u16,
                    pub wParamH: u16,
                }
                #[repr(transparent)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct HOT_KEY_MODIFIERS(pub u32);
                impl HOT_KEY_MODIFIERS {
                    pub const fn contains(&self, other: Self) -> bool {
                        self.0 & other.0 == other.0
                    }
                }
                impl core::ops::BitOr for HOT_KEY_MODIFIERS {
                    type Output = Self;
                    fn bitor(self, other: Self) -> Self {
                        Self(self.0 | other.0)
                    }
                }
                impl core::ops::BitAnd for HOT_KEY_MODIFIERS {
                    type Output = Self;
                    fn bitand(self, other: Self) -> Self {
                        Self(self.0 & other.0)
                    }
                }
                impl core::ops::BitOrAssign for HOT_KEY_MODIFIERS {
                    fn bitor_assign(&mut self, other: Self) {
                        self.0.bitor_assign(other.0);
                    }
                }
                impl core::ops::BitAndAssign for HOT_KEY_MODIFIERS {
                    fn bitand_assign(&mut self, other: Self) {
                        self.0.bitand_assign(other.0);
                    }
                }
                impl core::ops::Not for HOT_KEY_MODIFIERS {
                    type Output = Self;
                    fn not(self) -> Self {
                        Self(self.0.not())
                    }
                }
                #[repr(C)]
                #[derive(Clone, Copy)]
                pub struct INPUT {
                    pub r#type: INPUT_TYPE,
                    pub Anonymous: INPUT_0,
                }
                impl Default for INPUT {
                    fn default() -> Self {
                        unsafe { core::mem::zeroed() }
                    }
                }
                #[repr(C)]
                #[derive(Clone, Copy)]
                pub union INPUT_0 {
                    pub mi: MOUSEINPUT,
                    pub ki: KEYBDINPUT,
                    pub hi: HARDWAREINPUT,
                }
                impl Default for INPUT_0 {
                    fn default() -> Self {
                        unsafe { core::mem::zeroed() }
                    }
                }
                pub const INPUT_KEYBOARD: INPUT_TYPE = INPUT_TYPE(1);
                #[repr(transparent)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct INPUT_TYPE(pub u32);
                #[repr(C)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct KEYBDINPUT {
                    pub wVk: VIRTUAL_KEY,
                    pub wScan: u16,
                    pub dwFlags: KEYBD_EVENT_FLAGS,
                    pub time: u32,
                    pub dwExtraInfo: usize,
                }
                #[repr(transparent)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct KEYBD_EVENT_FLAGS(pub u32);
                impl KEYBD_EVENT_FLAGS {
                    pub const fn contains(&self, other: Self) -> bool {
                        self.0 & other.0 == other.0
                    }
                }
                impl core::ops::BitOr for KEYBD_EVENT_FLAGS {
                    type Output = Self;
                    fn bitor(self, other: Self) -> Self {
                        Self(self.0 | other.0)
                    }
                }
                impl core::ops::BitAnd for KEYBD_EVENT_FLAGS {
                    type Output = Self;
                    fn bitand(self, other: Self) -> Self {
                        Self(self.0 & other.0)
                    }
                }
                impl core::ops::BitOrAssign for KEYBD_EVENT_FLAGS {
                    fn bitor_assign(&mut self, other: Self) {
                        self.0.bitor_assign(other.0);
                    }
                }
                impl core::ops::BitAndAssign for KEYBD_EVENT_FLAGS {
                    fn bitand_assign(&mut self, other: Self) {
                        self.0.bitand_assign(other.0);
                    }
                }
                impl core::ops::Not for KEYBD_EVENT_FLAGS {
                    type Output = Self;
                    fn not(self) -> Self {
                        Self(self.0.not())
                    }
                }
                pub const KEYEVENTF_KEYUP: KEYBD_EVENT_FLAGS = KEYBD_EVENT_FLAGS(2);
                pub const MOD_ALT: HOT_KEY_MODIFIERS = HOT_KEY_MODIFIERS(1);
                pub const MOD_CONTROL: HOT_KEY_MODIFIERS = HOT_KEY_MODIFIERS(2);
                pub const MOD_NOREPEAT: HOT_KEY_MODIFIERS = HOT_KEY_MODIFIERS(16384);
                pub const MOD_SHIFT: HOT_KEY_MODIFIERS = HOT_KEY_MODIFIERS(4);
                pub const MOD_WIN: HOT_KEY_MODIFIERS = HOT_KEY_MODIFIERS(8);
                #[repr(C)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct MOUSEINPUT {
                    pub dx: i32,
                    pub dy: i32,
                    pub mouseData: u32,
                    pub dwFlags: MOUSE_EVENT_FLAGS,
                    pub time: u32,
                    pub dwExtraInfo: usize,
                }
                #[repr(transparent)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct MOUSE_EVENT_FLAGS(pub u32);
                impl MOUSE_EVENT_FLAGS {
                    pub const fn contains(&self, other: Self) -> bool {
                        self.0 & other.0 == other.0
                    }
                }
                impl core::ops::BitOr for MOUSE_EVENT_FLAGS {
                    type Output = Self;
                    fn bitor(self, other: Self) -> Self {
                        Self(self.0 | other.0)
                    }
                }
                impl core::ops::BitAnd for MOUSE_EVENT_FLAGS {
                    type Output = Self;
                    fn bitand(self, other: Self) -> Self {
                        Self(self.0 & other.0)
                    }
                }
                impl core::ops::BitOrAssign for MOUSE_EVENT_FLAGS {
                    fn bitor_assign(&mut self, other: Self) {
                        self.0.bitor_assign(other.0);
                    }
                }
                impl core::ops::BitAndAssign for MOUSE_EVENT_FLAGS {
                    fn bitand_assign(&mut self, other: Self) {
                        self.0.bitand_assign(other.0);
                    }
                }
                impl core::ops::Not for MOUSE_EVENT_FLAGS {
                    type Output = Self;
                    fn not(self) -> Self {
                        Self(self.0.not())
                    }
                }
                #[inline]
                pub unsafe fn RegisterHotKey(hwnd: Option<super::super::super::Foundation::HWND>, id: i32, fsmodifiers: HOT_KEY_MODIFIERS, vk: u32) -> windows_core::Result<()> {
                    windows_core::link!("user32.dll" "system" fn RegisterHotKey(hwnd : super::super::super::Foundation::HWND, id : i32, fsmodifiers : HOT_KEY_MODIFIERS, vk : u32) -> windows_core::BOOL);
                    unsafe { RegisterHotKey(hwnd.unwrap_or(core::mem::zeroed()) as _, id, fsmodifiers, vk).ok() }
                }
                #[inline]
                pub unsafe fn ReleaseCapture() -> windows_core::Result<()> {
                    windows_core::link!("user32.dll" "system" fn ReleaseCapture() -> windows_core::BOOL);
                    unsafe { ReleaseCapture().ok() }
                }
                #[inline]
                pub unsafe fn SendInput(pinputs: &[INPUT], cbsize: i32) -> u32 {
                    windows_core::link!("user32.dll" "system" fn SendInput(cinputs : u32, pinputs : *const INPUT, cbsize : i32) -> u32);
                    unsafe { SendInput(pinputs.len().try_into().unwrap(), core::mem::transmute(pinputs.as_ptr()), cbsize) }
                }
                #[inline]
                pub unsafe fn SetCapture(hwnd: super::super::super::Foundation::HWND) -> super::super::super::Foundation::HWND {
                    windows_core::link!("user32.dll" "system" fn SetCapture(hwnd : super::super::super::Foundation::HWND) -> super::super::super::Foundation::HWND);
                    unsafe { SetCapture(hwnd) }
                }
                #[inline]
                pub unsafe fn SetFocus(hwnd: Option<super::super::super::Foundation::HWND>) -> windows_core::Result<super::super::super::Foundation::HWND> {
                    windows_core::link!("user32.dll" "system" fn SetFocus(hwnd : super::super::super::Foundation::HWND) -> super::super::super::Foundation::HWND);
                    let result__ = unsafe { SetFocus(hwnd.unwrap_or(core::mem::zeroed()) as _) };
                    (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
                }
                pub const TME_LEAVE: TRACKMOUSEEVENT_FLAGS = TRACKMOUSEEVENT_FLAGS(2);
                #[repr(C)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct TRACKMOUSEEVENT {
                    pub cbSize: u32,
                    pub dwFlags: TRACKMOUSEEVENT_FLAGS,
                    pub hwndTrack: super::super::super::Foundation::HWND,
                    pub dwHoverTime: u32,
                }
                #[repr(transparent)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct TRACKMOUSEEVENT_FLAGS(pub u32);
                impl TRACKMOUSEEVENT_FLAGS {
                    pub const fn contains(&self, other: Self) -> bool {
                        self.0 & other.0 == other.0
                    }
                }
                impl core::ops::BitOr for TRACKMOUSEEVENT_FLAGS {
                    type Output = Self;
                    fn bitor(self, other: Self) -> Self {
                        Self(self.0 | other.0)
                    }
                }
                impl core::ops::BitAnd for TRACKMOUSEEVENT_FLAGS {
                    type Output = Self;
                    fn bitand(self, other: Self) -> Self {
                        Self(self.0 & other.0)
                    }
                }
                impl core::ops::BitOrAssign for TRACKMOUSEEVENT_FLAGS {
                    fn bitor_assign(&mut self, other: Self) {
                        self.0.bitor_assign(other.0);
                    }
                }
                impl core::ops::BitAndAssign for TRACKMOUSEEVENT_FLAGS {
                    fn bitand_assign(&mut self, other: Self) {
                        self.0.bitand_assign(other.0);
                    }
                }
                impl core::ops::Not for TRACKMOUSEEVENT_FLAGS {
                    type Output = Self;
                    fn not(self) -> Self {
                        Self(self.0.not())
                    }
                }
                #[inline]
                pub unsafe fn TrackMouseEvent(lpeventtrack: *mut TRACKMOUSEEVENT) -> windows_core::Result<()> {
                    windows_core::link!("user32.dll" "system" fn TrackMouseEvent(lpeventtrack : *mut TRACKMOUSEEVENT) -> windows_core::BOOL);
                    unsafe { TrackMouseEvent(lpeventtrack as _).ok() }
                }
                #[inline]
                pub unsafe fn UnregisterHotKey(hwnd: Option<super::super::super::Foundation::HWND>, id: i32) -> windows_core::Result<()> {
                    windows_core::link!("user32.dll" "system" fn UnregisterHotKey(hwnd : super::super::super::Foundation::HWND, id : i32) -> windows_core::BOOL);
                    unsafe { UnregisterHotKey(hwnd.unwrap_or(core::mem::zeroed()) as _, id).ok() }
                }
                #[repr(transparent)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct VIRTUAL_KEY(pub u16);
                pub const VK_A: VIRTUAL_KEY = VIRTUAL_KEY(65);
                pub const VK_BACK: VIRTUAL_KEY = VIRTUAL_KEY(8);
                pub const VK_C: VIRTUAL_KEY = VIRTUAL_KEY(67);
                pub const VK_CONTROL: VIRTUAL_KEY = VIRTUAL_KEY(17);
                pub const VK_DELETE: VIRTUAL_KEY = VIRTUAL_KEY(46);
                pub const VK_DOWN: VIRTUAL_KEY = VIRTUAL_KEY(40);
                pub const VK_END: VIRTUAL_KEY = VIRTUAL_KEY(35);
                pub const VK_ESCAPE: VIRTUAL_KEY = VIRTUAL_KEY(27);
                #[repr(C)]
                #[derive(Clone, Copy, Debug, Eq, PartialEq)]
                pub struct VK_F {
                    pub Vk: u8,
                    pub NLSFEProcType: u8,
                    pub NLSFEProcCurrent: u8,
                    pub NLSFEProcSwitch: u8,
                    pub NLSFEProc: [VK_FPARAM; 8],
                    pub NLSFEProcAlt: [VK_FPARAM; 8],
                }
                impl Default for VK_F {
                    fn default() -> Self {
                        unsafe { core::mem::zeroed() }
                    }
                }
                pub const VK_F: VIRTUAL_KEY = VIRTUAL_KEY(70);
                #[repr(C)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct VK_FPARAM {
                    pub NLSFEProcIndex: u8,
                    pub NLSFEProcParam: u32,
                }
                pub const VK_HOME: VIRTUAL_KEY = VIRTUAL_KEY(36);
                pub const VK_INSERT: VIRTUAL_KEY = VIRTUAL_KEY(45);
                pub const VK_LEFT: VIRTUAL_KEY = VIRTUAL_KEY(37);
                pub const VK_LMENU: VIRTUAL_KEY = VIRTUAL_KEY(164);
                pub const VK_LSHIFT: VIRTUAL_KEY = VIRTUAL_KEY(160);
                pub const VK_LWIN: VIRTUAL_KEY = VIRTUAL_KEY(91);
                pub const VK_MENU: VIRTUAL_KEY = VIRTUAL_KEY(18);
                pub const VK_NEXT: VIRTUAL_KEY = VIRTUAL_KEY(34);
                pub const VK_PRIOR: VIRTUAL_KEY = VIRTUAL_KEY(33);
                pub const VK_RETURN: VIRTUAL_KEY = VIRTUAL_KEY(13);
                pub const VK_RIGHT: VIRTUAL_KEY = VIRTUAL_KEY(39);
                pub const VK_RMENU: VIRTUAL_KEY = VIRTUAL_KEY(165);
                pub const VK_RSHIFT: VIRTUAL_KEY = VIRTUAL_KEY(161);
                pub const VK_RWIN: VIRTUAL_KEY = VIRTUAL_KEY(92);
                pub const VK_SHIFT: VIRTUAL_KEY = VIRTUAL_KEY(16);
                pub const VK_SNAPSHOT: VIRTUAL_KEY = VIRTUAL_KEY(44);
                pub const VK_SPACE: VIRTUAL_KEY = VIRTUAL_KEY(32);
                pub const VK_TAB: VIRTUAL_KEY = VIRTUAL_KEY(9);
                pub const VK_UP: VIRTUAL_KEY = VIRTUAL_KEY(38);
                pub const VK_V: VIRTUAL_KEY = VIRTUAL_KEY(86);
                pub const VK_X: VIRTUAL_KEY = VIRTUAL_KEY(88);
                pub const VK_Y: VIRTUAL_KEY = VIRTUAL_KEY(89);
                pub const VK_Z: VIRTUAL_KEY = VIRTUAL_KEY(90);
            }
            pub mod Touch {
                #[inline]
                pub unsafe fn CloseGestureInfoHandle(hgestureinfo: HGESTUREINFO) -> windows_core::Result<()> {
                    windows_core::link!("user32.dll" "system" fn CloseGestureInfoHandle(hgestureinfo : HGESTUREINFO) -> windows_core::BOOL);
                    unsafe { CloseGestureInfoHandle(hgestureinfo).ok() }
                }
                #[repr(C)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct GESTURECONFIG {
                    pub dwID: GESTURECONFIG_ID,
                    pub dwWant: u32,
                    pub dwBlock: u32,
                }
                #[repr(transparent)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct GESTURECONFIG_ID(pub u32);
                impl GESTURECONFIG_ID {
                    pub const fn contains(&self, other: Self) -> bool {
                        self.0 & other.0 == other.0
                    }
                }
                impl core::ops::BitOr for GESTURECONFIG_ID {
                    type Output = Self;
                    fn bitor(self, other: Self) -> Self {
                        Self(self.0 | other.0)
                    }
                }
                impl core::ops::BitAnd for GESTURECONFIG_ID {
                    type Output = Self;
                    fn bitand(self, other: Self) -> Self {
                        Self(self.0 & other.0)
                    }
                }
                impl core::ops::BitOrAssign for GESTURECONFIG_ID {
                    fn bitor_assign(&mut self, other: Self) {
                        self.0.bitor_assign(other.0);
                    }
                }
                impl core::ops::BitAndAssign for GESTURECONFIG_ID {
                    fn bitand_assign(&mut self, other: Self) {
                        self.0.bitand_assign(other.0);
                    }
                }
                impl core::ops::Not for GESTURECONFIG_ID {
                    type Output = Self;
                    fn not(self) -> Self {
                        Self(self.0.not())
                    }
                }
                #[repr(C)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct GESTUREINFO {
                    pub cbSize: u32,
                    pub dwFlags: u32,
                    pub dwID: u32,
                    pub hwndTarget: super::super::super::Foundation::HWND,
                    pub ptsLocation: super::super::super::Foundation::POINTS,
                    pub dwInstanceID: u32,
                    pub dwSequenceID: u32,
                    pub ullArguments: u64,
                    pub cbExtraArgs: u32,
                }
                pub const GID_PAN: GESTURECONFIG_ID = GESTURECONFIG_ID(4);
                #[inline]
                pub unsafe fn GetGestureInfo(hgestureinfo: HGESTUREINFO, pgestureinfo: *mut GESTUREINFO) -> windows_core::Result<()> {
                    windows_core::link!("user32.dll" "system" fn GetGestureInfo(hgestureinfo : HGESTUREINFO, pgestureinfo : *mut GESTUREINFO) -> windows_core::BOOL);
                    unsafe { GetGestureInfo(hgestureinfo, pgestureinfo as _).ok() }
                }
                #[repr(transparent)]
                #[derive(Clone, Copy, Debug, PartialEq, Eq)]
                pub struct HGESTUREINFO(pub *mut core::ffi::c_void);
                impl Default for HGESTUREINFO {
                    fn default() -> Self {
                        Self(core::ptr::null_mut())
                    }
                }
                impl HGESTUREINFO {
                    pub fn is_invalid(&self) -> bool {
                        self.0 == -1 as _ || self.0 == 0 as _
                    }
                }
                impl windows_core::Free for HGESTUREINFO {
                    #[inline]
                    unsafe fn free(&mut self) {
                        if !self.is_invalid() {
                            windows_core::link!("user32.dll" "system" fn CloseGestureInfoHandle(hgestureinfo : *mut core::ffi::c_void) -> i32);
                            unsafe {
                                CloseGestureInfoHandle(self.0);
                            }
                        }
                    }
                }
                #[inline]
                pub unsafe fn SetGestureConfig(hwnd: super::super::super::Foundation::HWND, dwreserved: u32, pgestureconfig: &[GESTURECONFIG], cbsize: u32) -> windows_core::Result<()> {
                    windows_core::link!("user32.dll" "system" fn SetGestureConfig(hwnd : super::super::super::Foundation::HWND, dwreserved : u32, cids : u32, pgestureconfig : *const GESTURECONFIG, cbsize : u32) -> windows_core::BOOL);
                    unsafe { SetGestureConfig(hwnd, dwreserved, pgestureconfig.len().try_into().unwrap(), core::mem::transmute(pgestureconfig.as_ptr()), cbsize).ok() }
                }
            }
        }
        pub mod WindowsAndMessaging {
            #[inline]
            pub unsafe fn AllowSetForegroundWindow(dwprocessid: u32) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn AllowSetForegroundWindow(dwprocessid : u32) -> windows_core::BOOL);
                unsafe { AllowSetForegroundWindow(dwprocessid).ok() }
            }
            #[inline]
            pub unsafe fn AppendMenuW<P3>(hmenu: HMENU, uflags: MENU_ITEM_FLAGS, uidnewitem: usize, lpnewitem: P3) -> windows_core::Result<()>
            where
                P3: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("user32.dll" "system" fn AppendMenuW(hmenu : HMENU, uflags : MENU_ITEM_FLAGS, uidnewitem : usize, lpnewitem : windows_core::PCWSTR) -> windows_core::BOOL);
                unsafe { AppendMenuW(hmenu, uflags, uidnewitem, lpnewitem.param().abi()).ok() }
            }
            pub const CS_DBLCLKS: WNDCLASS_STYLES = WNDCLASS_STYLES(8);
            #[inline]
            pub unsafe fn CreatePopupMenu() -> windows_core::Result<HMENU> {
                windows_core::link!("user32.dll" "system" fn CreatePopupMenu() -> HMENU);
                let result__ = unsafe { CreatePopupMenu() };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
            #[inline]
            pub unsafe fn CreateWindowExW<P1, P2>(dwexstyle: WINDOW_EX_STYLE, lpclassname: P1, lpwindowname: P2, dwstyle: WINDOW_STYLE, x: i32, y: i32, nwidth: i32, nheight: i32, hwndparent: Option<super::super::Foundation::HWND>, hmenu: Option<HMENU>, hinstance: Option<super::super::Foundation::HINSTANCE>, lpparam: Option<*const core::ffi::c_void>) -> windows_core::Result<super::super::Foundation::HWND>
            where
                P1: windows_core::Param<windows_core::PCWSTR>,
                P2: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("user32.dll" "system" fn CreateWindowExW(dwexstyle : WINDOW_EX_STYLE, lpclassname : windows_core::PCWSTR, lpwindowname : windows_core::PCWSTR, dwstyle : WINDOW_STYLE, x : i32, y : i32, nwidth : i32, nheight : i32, hwndparent : super::super::Foundation::HWND, hmenu : HMENU, hinstance : super::super::Foundation::HINSTANCE, lpparam : *const core::ffi::c_void) -> super::super::Foundation::HWND);
                let result__ = unsafe { CreateWindowExW(dwexstyle, lpclassname.param().abi(), lpwindowname.param().abi(), dwstyle, x, y, nwidth, nheight, hwndparent.unwrap_or(core::mem::zeroed()) as _, hmenu.unwrap_or(core::mem::zeroed()) as _, hinstance.unwrap_or(core::mem::zeroed()) as _, lpparam.unwrap_or(core::mem::zeroed()) as _) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
            #[inline]
            pub unsafe fn DefWindowProcW(hwnd: super::super::Foundation::HWND, msg: u32, wparam: super::super::Foundation::WPARAM, lparam: super::super::Foundation::LPARAM) -> super::super::Foundation::LRESULT {
                windows_core::link!("user32.dll" "system" fn DefWindowProcW(hwnd : super::super::Foundation::HWND, msg : u32, wparam : super::super::Foundation::WPARAM, lparam : super::super::Foundation::LPARAM) -> super::super::Foundation::LRESULT);
                unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
            }
            #[inline]
            pub unsafe fn DestroyCursor(hcursor: HCURSOR) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn DestroyCursor(hcursor : HCURSOR) -> windows_core::BOOL);
                unsafe { DestroyCursor(hcursor).ok() }
            }
            #[inline]
            pub unsafe fn DestroyIcon(hicon: HICON) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn DestroyIcon(hicon : HICON) -> windows_core::BOOL);
                unsafe { DestroyIcon(hicon).ok() }
            }
            #[inline]
            pub unsafe fn DestroyMenu(hmenu: HMENU) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn DestroyMenu(hmenu : HMENU) -> windows_core::BOOL);
                unsafe { DestroyMenu(hmenu).ok() }
            }
            #[inline]
            pub unsafe fn DestroyWindow(hwnd: super::super::Foundation::HWND) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn DestroyWindow(hwnd : super::super::Foundation::HWND) -> windows_core::BOOL);
                unsafe { DestroyWindow(hwnd).ok() }
            }
            #[inline]
            pub unsafe fn DispatchMessageW(lpmsg: *const MSG) -> super::super::Foundation::LRESULT {
                windows_core::link!("user32.dll" "system" fn DispatchMessageW(lpmsg : *const MSG) -> super::super::Foundation::LRESULT);
                unsafe { DispatchMessageW(lpmsg) }
            }
            #[inline]
            pub unsafe fn EnumWindows(lpenumfunc: WNDENUMPROC, lparam: super::super::Foundation::LPARAM) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn EnumWindows(lpenumfunc : WNDENUMPROC, lparam : super::super::Foundation::LPARAM) -> windows_core::BOOL);
                unsafe { EnumWindows(lpenumfunc, lparam).ok() }
            }
            #[inline]
            pub unsafe fn FindWindowW<P0, P1>(lpclassname: P0, lpwindowname: P1) -> windows_core::Result<super::super::Foundation::HWND>
            where
                P0: windows_core::Param<windows_core::PCWSTR>,
                P1: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("user32.dll" "system" fn FindWindowW(lpclassname : windows_core::PCWSTR, lpwindowname : windows_core::PCWSTR) -> super::super::Foundation::HWND);
                let result__ = unsafe { FindWindowW(lpclassname.param().abi(), lpwindowname.param().abi()) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct GDI_IMAGE_TYPE(pub u32);
            pub const GF_BEGIN: u32 = 1;
            pub const GWLP_USERDATA: WINDOW_LONG_PTR_INDEX = WINDOW_LONG_PTR_INDEX(-21);
            pub const GWL_EXSTYLE: WINDOW_LONG_PTR_INDEX = WINDOW_LONG_PTR_INDEX(-20);
            #[inline]
            pub unsafe fn GetClassNameW(hwnd: super::super::Foundation::HWND, lpclassname: &mut [u16]) -> i32 {
                windows_core::link!("user32.dll" "system" fn GetClassNameW(hwnd : super::super::Foundation::HWND, lpclassname : windows_core::PWSTR, nmaxcount : i32) -> i32);
                unsafe { GetClassNameW(hwnd, core::mem::transmute(lpclassname.as_mut_ptr()), lpclassname.len().try_into().unwrap()) }
            }
            #[inline]
            pub unsafe fn GetClientRect(hwnd: super::super::Foundation::HWND, lprect: *mut super::super::Foundation::RECT) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn GetClientRect(hwnd : super::super::Foundation::HWND, lprect : *mut super::super::Foundation::RECT) -> windows_core::BOOL);
                unsafe { GetClientRect(hwnd, lprect as _).ok() }
            }
            #[inline]
            pub unsafe fn GetCursorPos(lppoint: *mut super::super::Foundation::POINT) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn GetCursorPos(lppoint : *mut super::super::Foundation::POINT) -> windows_core::BOOL);
                unsafe { GetCursorPos(lppoint as _).ok() }
            }
            #[inline]
            pub unsafe fn GetForegroundWindow() -> super::super::Foundation::HWND {
                windows_core::link!("user32.dll" "system" fn GetForegroundWindow() -> super::super::Foundation::HWND);
                unsafe { GetForegroundWindow() }
            }
            #[inline]
            pub unsafe fn GetMessageTime() -> i32 {
                windows_core::link!("user32.dll" "system" fn GetMessageTime() -> i32);
                unsafe { GetMessageTime() }
            }
            #[inline]
            pub unsafe fn GetMessageW(lpmsg: *mut MSG, hwnd: Option<super::super::Foundation::HWND>, wmsgfiltermin: u32, wmsgfiltermax: u32) -> windows_core::BOOL {
                windows_core::link!("user32.dll" "system" fn GetMessageW(lpmsg : *mut MSG, hwnd : super::super::Foundation::HWND, wmsgfiltermin : u32, wmsgfiltermax : u32) -> windows_core::BOOL);
                unsafe { GetMessageW(lpmsg as _, hwnd.unwrap_or(core::mem::zeroed()) as _, wmsgfiltermin, wmsgfiltermax) }
            }
            #[inline]
            pub unsafe fn GetSystemMetrics(nindex: SYSTEM_METRICS_INDEX) -> i32 {
                windows_core::link!("user32.dll" "system" fn GetSystemMetrics(nindex : SYSTEM_METRICS_INDEX) -> i32);
                unsafe { GetSystemMetrics(nindex) }
            }
            #[cfg(any(target_arch = "aarch64", target_arch = "arm64ec", target_arch = "x86_64"))]
            #[inline]
            pub unsafe fn GetWindowLongPtrW(hwnd: super::super::Foundation::HWND, nindex: WINDOW_LONG_PTR_INDEX) -> isize {
                windows_core::link!("user32.dll" "system" fn GetWindowLongPtrW(hwnd : super::super::Foundation::HWND, nindex : WINDOW_LONG_PTR_INDEX) -> isize);
                unsafe { GetWindowLongPtrW(hwnd, nindex) }
            }
            #[cfg(target_pointer_width = "32")]
            pub use GetWindowLongW as GetWindowLongPtrW;
            #[inline]
            pub unsafe fn GetWindowLongW(hwnd: super::super::Foundation::HWND, nindex: WINDOW_LONG_PTR_INDEX) -> i32 {
                windows_core::link!("user32.dll" "system" fn GetWindowLongW(hwnd : super::super::Foundation::HWND, nindex : WINDOW_LONG_PTR_INDEX) -> i32);
                unsafe { GetWindowLongW(hwnd, nindex) }
            }
            #[inline]
            pub unsafe fn GetWindowRect(hwnd: super::super::Foundation::HWND, lprect: *mut super::super::Foundation::RECT) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn GetWindowRect(hwnd : super::super::Foundation::HWND, lprect : *mut super::super::Foundation::RECT) -> windows_core::BOOL);
                unsafe { GetWindowRect(hwnd, lprect as _).ok() }
            }
            #[inline]
            pub unsafe fn GetWindowThreadProcessId(hwnd: super::super::Foundation::HWND, lpdwprocessid: Option<*mut u32>) -> u32 {
                windows_core::link!("user32.dll" "system" fn GetWindowThreadProcessId(hwnd : super::super::Foundation::HWND, lpdwprocessid : *mut u32) -> u32);
                unsafe { GetWindowThreadProcessId(hwnd, lpdwprocessid.unwrap_or(core::mem::zeroed()) as _) }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub struct HCURSOR(pub *mut core::ffi::c_void);
            impl Default for HCURSOR {
                fn default() -> Self {
                    Self(core::ptr::null_mut())
                }
            }
            impl HCURSOR {
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1 as _ || self.0 == 0 as _
                }
            }
            impl windows_core::Free for HCURSOR {
                #[inline]
                unsafe fn free(&mut self) {
                    if !self.is_invalid() {
                        windows_core::link!("user32.dll" "system" fn DestroyCursor(hcursor : *mut core::ffi::c_void) -> i32);
                        unsafe {
                            DestroyCursor(self.0);
                        }
                    }
                }
            }
            impl windows_core::imp::CanInto<HICON> for HCURSOR {}
            impl From<HCURSOR> for HICON {
                fn from(value: HCURSOR) -> Self {
                    Self(value.0)
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub struct HICON(pub *mut core::ffi::c_void);
            impl Default for HICON {
                fn default() -> Self {
                    Self(core::ptr::null_mut())
                }
            }
            impl HICON {
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1 as _ || self.0 == 0 as _
                }
            }
            impl windows_core::Free for HICON {
                #[inline]
                unsafe fn free(&mut self) {
                    if !self.is_invalid() {
                        windows_core::link!("user32.dll" "system" fn DestroyIcon(hicon : *mut core::ffi::c_void) -> i32);
                        unsafe {
                            DestroyIcon(self.0);
                        }
                    }
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub struct HMENU(pub *mut core::ffi::c_void);
            impl Default for HMENU {
                fn default() -> Self {
                    Self(core::ptr::null_mut())
                }
            }
            impl HMENU {
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1 as _ || self.0 == 0 as _
                }
            }
            impl windows_core::Free for HMENU {
                #[inline]
                unsafe fn free(&mut self) {
                    if !self.is_invalid() {
                        windows_core::link!("user32.dll" "system" fn DestroyMenu(hmenu : *mut core::ffi::c_void) -> i32);
                        unsafe {
                            DestroyMenu(self.0);
                        }
                    }
                }
            }
            pub const HTBOTTOM: u32 = 15;
            pub const HTCAPTION: u32 = 2;
            pub const HTCLIENT: u32 = 1;
            pub const HTLEFT: u32 = 10;
            pub const HTRIGHT: u32 = 11;
            pub const HTTOP: u32 = 12;
            pub const IDC_ARROW: windows_core::PCWSTR = windows_core::PCWSTR(32512 as _);
            pub const IDC_CROSS: windows_core::PCWSTR = windows_core::PCWSTR(32515 as _);
            pub const IDC_IBEAM: windows_core::PCWSTR = windows_core::PCWSTR(32513 as _);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct IMAGE_FLAGS(pub u32);
            impl IMAGE_FLAGS {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for IMAGE_FLAGS {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for IMAGE_FLAGS {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for IMAGE_FLAGS {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for IMAGE_FLAGS {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for IMAGE_FLAGS {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            pub const IMAGE_ICON: GDI_IMAGE_TYPE = GDI_IMAGE_TYPE(1);
            #[inline]
            pub unsafe fn IsIconic(hwnd: super::super::Foundation::HWND) -> windows_core::BOOL {
                windows_core::link!("user32.dll" "system" fn IsIconic(hwnd : super::super::Foundation::HWND) -> windows_core::BOOL);
                unsafe { IsIconic(hwnd) }
            }
            #[inline]
            pub unsafe fn IsWindowVisible(hwnd: super::super::Foundation::HWND) -> windows_core::BOOL {
                windows_core::link!("user32.dll" "system" fn IsWindowVisible(hwnd : super::super::Foundation::HWND) -> windows_core::BOOL);
                unsafe { IsWindowVisible(hwnd) }
            }
            #[inline]
            pub unsafe fn KillTimer(hwnd: Option<super::super::Foundation::HWND>, uidevent: usize) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn KillTimer(hwnd : super::super::Foundation::HWND, uidevent : usize) -> windows_core::BOOL);
                unsafe { KillTimer(hwnd.unwrap_or(core::mem::zeroed()) as _, uidevent).ok() }
            }
            pub const LR_DEFAULTCOLOR: IMAGE_FLAGS = IMAGE_FLAGS(0);
            #[inline]
            pub unsafe fn LoadCursorW<P1>(hinstance: Option<super::super::Foundation::HINSTANCE>, lpcursorname: P1) -> windows_core::Result<HCURSOR>
            where
                P1: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("user32.dll" "system" fn LoadCursorW(hinstance : super::super::Foundation::HINSTANCE, lpcursorname : windows_core::PCWSTR) -> HCURSOR);
                let result__ = unsafe { LoadCursorW(hinstance.unwrap_or(core::mem::zeroed()) as _, lpcursorname.param().abi()) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
            #[inline]
            pub unsafe fn LoadIconW<P1>(hinstance: Option<super::super::Foundation::HINSTANCE>, lpiconname: P1) -> windows_core::Result<HICON>
            where
                P1: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("user32.dll" "system" fn LoadIconW(hinstance : super::super::Foundation::HINSTANCE, lpiconname : windows_core::PCWSTR) -> HICON);
                let result__ = unsafe { LoadIconW(hinstance.unwrap_or(core::mem::zeroed()) as _, lpiconname.param().abi()) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
            #[inline]
            pub unsafe fn LoadImageW<P1>(hinst: Option<super::super::Foundation::HINSTANCE>, name: P1, r#type: GDI_IMAGE_TYPE, cx: i32, cy: i32, fuload: IMAGE_FLAGS) -> windows_core::Result<super::super::Foundation::HANDLE>
            where
                P1: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("user32.dll" "system" fn LoadImageW(hinst : super::super::Foundation::HINSTANCE, name : windows_core::PCWSTR, r#type : GDI_IMAGE_TYPE, cx : i32, cy : i32, fuload : IMAGE_FLAGS) -> super::super::Foundation::HANDLE);
                let result__ = unsafe { LoadImageW(hinst.unwrap_or(core::mem::zeroed()) as _, name.param().abi(), r#type, cx, cy, fuload) };
                (!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)
            }
            pub const MA_ACTIVATE: u32 = 1;
            pub const MA_NOACTIVATE: u32 = 3;
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct MENU_ITEM_FLAGS(pub u32);
            impl MENU_ITEM_FLAGS {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for MENU_ITEM_FLAGS {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for MENU_ITEM_FLAGS {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for MENU_ITEM_FLAGS {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for MENU_ITEM_FLAGS {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for MENU_ITEM_FLAGS {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            pub const MF_CHECKED: MENU_ITEM_FLAGS = MENU_ITEM_FLAGS(8);
            pub const MF_SEPARATOR: MENU_ITEM_FLAGS = MENU_ITEM_FLAGS(2048);
            pub const MF_STRING: MENU_ITEM_FLAGS = MENU_ITEM_FLAGS(0);
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct MINMAXINFO {
                pub ptReserved: super::super::Foundation::POINT,
                pub ptMaxSize: super::super::Foundation::POINT,
                pub ptMaxPosition: super::super::Foundation::POINT,
                pub ptMinTrackSize: super::super::Foundation::POINT,
                pub ptMaxTrackSize: super::super::Foundation::POINT,
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct MSG {
                pub hwnd: super::super::Foundation::HWND,
                pub message: u32,
                pub wParam: super::super::Foundation::WPARAM,
                pub lParam: super::super::Foundation::LPARAM,
                pub time: u32,
                pub pt: super::super::Foundation::POINT,
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct PEEK_MESSAGE_REMOVE_TYPE(pub u32);
            impl PEEK_MESSAGE_REMOVE_TYPE {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for PEEK_MESSAGE_REMOVE_TYPE {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for PEEK_MESSAGE_REMOVE_TYPE {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for PEEK_MESSAGE_REMOVE_TYPE {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for PEEK_MESSAGE_REMOVE_TYPE {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for PEEK_MESSAGE_REMOVE_TYPE {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            pub const PM_REMOVE: PEEK_MESSAGE_REMOVE_TYPE = PEEK_MESSAGE_REMOVE_TYPE(1);
            #[inline]
            pub unsafe fn PeekMessageW(lpmsg: *mut MSG, hwnd: Option<super::super::Foundation::HWND>, wmsgfiltermin: u32, wmsgfiltermax: u32, wremovemsg: PEEK_MESSAGE_REMOVE_TYPE) -> windows_core::BOOL {
                windows_core::link!("user32.dll" "system" fn PeekMessageW(lpmsg : *mut MSG, hwnd : super::super::Foundation::HWND, wmsgfiltermin : u32, wmsgfiltermax : u32, wremovemsg : PEEK_MESSAGE_REMOVE_TYPE) -> windows_core::BOOL);
                unsafe { PeekMessageW(lpmsg as _, hwnd.unwrap_or(core::mem::zeroed()) as _, wmsgfiltermin, wmsgfiltermax, wremovemsg) }
            }
            #[inline]
            pub unsafe fn PostMessageW(hwnd: Option<super::super::Foundation::HWND>, msg: u32, wparam: super::super::Foundation::WPARAM, lparam: super::super::Foundation::LPARAM) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn PostMessageW(hwnd : super::super::Foundation::HWND, msg : u32, wparam : super::super::Foundation::WPARAM, lparam : super::super::Foundation::LPARAM) -> windows_core::BOOL);
                unsafe { PostMessageW(hwnd.unwrap_or(core::mem::zeroed()) as _, msg, wparam, lparam).ok() }
            }
            #[inline]
            pub unsafe fn PostQuitMessage(nexitcode: i32) {
                windows_core::link!("user32.dll" "system" fn PostQuitMessage(nexitcode : i32));
                unsafe { PostQuitMessage(nexitcode) }
            }
            pub const RI_MOUSE_LEFT_BUTTON_DOWN: u32 = 1;
            pub const RI_MOUSE_MIDDLE_BUTTON_DOWN: u32 = 16;
            pub const RI_MOUSE_RIGHT_BUTTON_DOWN: u32 = 4;
            #[inline]
            pub unsafe fn RegisterClassW(lpwndclass: *const WNDCLASSW) -> u16 {
                windows_core::link!("user32.dll" "system" fn RegisterClassW(lpwndclass : *const WNDCLASSW) -> u16);
                unsafe { RegisterClassW(lpwndclass) }
            }
            #[inline]
            pub unsafe fn RegisterWindowMessageW<P0>(lpstring: P0) -> u32
            where
                P0: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("user32.dll" "system" fn RegisterWindowMessageW(lpstring : windows_core::PCWSTR) -> u32);
                unsafe { RegisterWindowMessageW(lpstring.param().abi()) }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct SEND_MESSAGE_TIMEOUT_FLAGS(pub u32);
            impl SEND_MESSAGE_TIMEOUT_FLAGS {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for SEND_MESSAGE_TIMEOUT_FLAGS {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for SEND_MESSAGE_TIMEOUT_FLAGS {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for SEND_MESSAGE_TIMEOUT_FLAGS {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for SEND_MESSAGE_TIMEOUT_FLAGS {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for SEND_MESSAGE_TIMEOUT_FLAGS {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct SET_WINDOW_POS_FLAGS(pub u32);
            impl SET_WINDOW_POS_FLAGS {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for SET_WINDOW_POS_FLAGS {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for SET_WINDOW_POS_FLAGS {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for SET_WINDOW_POS_FLAGS {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for SET_WINDOW_POS_FLAGS {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for SET_WINDOW_POS_FLAGS {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct SHOW_WINDOW_CMD(pub i32);
            pub const SIZE_MINIMIZED: u32 = 1;
            pub const SMTO_ABORTIFHUNG: SEND_MESSAGE_TIMEOUT_FLAGS = SEND_MESSAGE_TIMEOUT_FLAGS(2);
            pub const SM_CXSMICON: SYSTEM_METRICS_INDEX = SYSTEM_METRICS_INDEX(49);
            pub const SM_CXVIRTUALSCREEN: SYSTEM_METRICS_INDEX = SYSTEM_METRICS_INDEX(78);
            pub const SM_CYSMICON: SYSTEM_METRICS_INDEX = SYSTEM_METRICS_INDEX(50);
            pub const SM_CYVIRTUALSCREEN: SYSTEM_METRICS_INDEX = SYSTEM_METRICS_INDEX(79);
            pub const SM_XVIRTUALSCREEN: SYSTEM_METRICS_INDEX = SYSTEM_METRICS_INDEX(76);
            pub const SM_YVIRTUALSCREEN: SYSTEM_METRICS_INDEX = SYSTEM_METRICS_INDEX(77);
            pub const SPI_GETCLIENTAREAANIMATION: SYSTEM_PARAMETERS_INFO_ACTION = SYSTEM_PARAMETERS_INFO_ACTION(4162);
            pub const SPI_GETHIGHCONTRAST: SYSTEM_PARAMETERS_INFO_ACTION = SYSTEM_PARAMETERS_INFO_ACTION(66);
            pub const SWP_FRAMECHANGED: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(32);
            pub const SWP_NOACTIVATE: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(16);
            pub const SWP_NOMOVE: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(2);
            pub const SWP_NOSIZE: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(1);
            pub const SWP_NOZORDER: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(4);
            pub const SW_HIDE: SHOW_WINDOW_CMD = SHOW_WINDOW_CMD(0);
            pub const SW_RESTORE: SHOW_WINDOW_CMD = SHOW_WINDOW_CMD(9);
            pub const SW_SHOW: SHOW_WINDOW_CMD = SHOW_WINDOW_CMD(5);
            pub const SW_SHOWNOACTIVATE: SHOW_WINDOW_CMD = SHOW_WINDOW_CMD(4);
            pub const SW_SHOWNORMAL: SHOW_WINDOW_CMD = SHOW_WINDOW_CMD(1);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct SYSTEM_METRICS_INDEX(pub i32);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct SYSTEM_PARAMETERS_INFO_ACTION(pub u32);
            impl SYSTEM_PARAMETERS_INFO_ACTION {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for SYSTEM_PARAMETERS_INFO_ACTION {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for SYSTEM_PARAMETERS_INFO_ACTION {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for SYSTEM_PARAMETERS_INFO_ACTION {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for SYSTEM_PARAMETERS_INFO_ACTION {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for SYSTEM_PARAMETERS_INFO_ACTION {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(pub u32);
            impl SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            #[inline]
            pub unsafe fn SendMessageTimeoutW(hwnd: super::super::Foundation::HWND, msg: u32, wparam: super::super::Foundation::WPARAM, lparam: super::super::Foundation::LPARAM, fuflags: SEND_MESSAGE_TIMEOUT_FLAGS, utimeout: u32, lpdwresult: Option<*mut usize>) -> super::super::Foundation::LRESULT {
                windows_core::link!("user32.dll" "system" fn SendMessageTimeoutW(hwnd : super::super::Foundation::HWND, msg : u32, wparam : super::super::Foundation::WPARAM, lparam : super::super::Foundation::LPARAM, fuflags : SEND_MESSAGE_TIMEOUT_FLAGS, utimeout : u32, lpdwresult : *mut usize) -> super::super::Foundation::LRESULT);
                unsafe { SendMessageTimeoutW(hwnd, msg, wparam, lparam, fuflags, utimeout, lpdwresult.unwrap_or(core::mem::zeroed()) as _) }
            }
            #[inline]
            pub unsafe fn SendMessageW(hwnd: super::super::Foundation::HWND, msg: u32, wparam: Option<super::super::Foundation::WPARAM>, lparam: Option<super::super::Foundation::LPARAM>) -> super::super::Foundation::LRESULT {
                windows_core::link!("user32.dll" "system" fn SendMessageW(hwnd : super::super::Foundation::HWND, msg : u32, wparam : super::super::Foundation::WPARAM, lparam : super::super::Foundation::LPARAM) -> super::super::Foundation::LRESULT);
                unsafe { SendMessageW(hwnd, msg, wparam.unwrap_or(core::mem::zeroed()) as _, lparam.unwrap_or(core::mem::zeroed()) as _) }
            }
            #[inline]
            pub unsafe fn SetCursor(hcursor: Option<HCURSOR>) -> HCURSOR {
                windows_core::link!("user32.dll" "system" fn SetCursor(hcursor : HCURSOR) -> HCURSOR);
                unsafe { SetCursor(hcursor.unwrap_or(core::mem::zeroed()) as _) }
            }
            #[inline]
            pub unsafe fn SetForegroundWindow(hwnd: super::super::Foundation::HWND) -> windows_core::BOOL {
                windows_core::link!("user32.dll" "system" fn SetForegroundWindow(hwnd : super::super::Foundation::HWND) -> windows_core::BOOL);
                unsafe { SetForegroundWindow(hwnd) }
            }
            #[inline]
            pub unsafe fn SetTimer(hwnd: Option<super::super::Foundation::HWND>, nidevent: usize, uelapse: u32, lptimerfunc: TIMERPROC) -> usize {
                windows_core::link!("user32.dll" "system" fn SetTimer(hwnd : super::super::Foundation::HWND, nidevent : usize, uelapse : u32, lptimerfunc : TIMERPROC) -> usize);
                unsafe { SetTimer(hwnd.unwrap_or(core::mem::zeroed()) as _, nidevent, uelapse, lptimerfunc) }
            }
            #[cfg(any(target_arch = "aarch64", target_arch = "arm64ec", target_arch = "x86_64"))]
            #[inline]
            pub unsafe fn SetWindowLongPtrW(hwnd: super::super::Foundation::HWND, nindex: WINDOW_LONG_PTR_INDEX, dwnewlong: isize) -> isize {
                windows_core::link!("user32.dll" "system" fn SetWindowLongPtrW(hwnd : super::super::Foundation::HWND, nindex : WINDOW_LONG_PTR_INDEX, dwnewlong : isize) -> isize);
                unsafe { SetWindowLongPtrW(hwnd, nindex, dwnewlong) }
            }
            #[cfg(target_pointer_width = "32")]
            pub use SetWindowLongW as SetWindowLongPtrW;
            #[inline]
            pub unsafe fn SetWindowLongW(hwnd: super::super::Foundation::HWND, nindex: WINDOW_LONG_PTR_INDEX, dwnewlong: i32) -> i32 {
                windows_core::link!("user32.dll" "system" fn SetWindowLongW(hwnd : super::super::Foundation::HWND, nindex : WINDOW_LONG_PTR_INDEX, dwnewlong : i32) -> i32);
                unsafe { SetWindowLongW(hwnd, nindex, dwnewlong) }
            }
            #[inline]
            pub unsafe fn SetWindowPos(hwnd: super::super::Foundation::HWND, hwndinsertafter: Option<super::super::Foundation::HWND>, x: i32, y: i32, cx: i32, cy: i32, uflags: SET_WINDOW_POS_FLAGS) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn SetWindowPos(hwnd : super::super::Foundation::HWND, hwndinsertafter : super::super::Foundation::HWND, x : i32, y : i32, cx : i32, cy : i32, uflags : SET_WINDOW_POS_FLAGS) -> windows_core::BOOL);
                unsafe { SetWindowPos(hwnd, hwndinsertafter.unwrap_or(core::mem::zeroed()) as _, x, y, cx, cy, uflags).ok() }
            }
            #[inline]
            pub unsafe fn SetWindowTextW<P1>(hwnd: super::super::Foundation::HWND, lpstring: P1) -> windows_core::Result<()>
            where
                P1: windows_core::Param<windows_core::PCWSTR>,
            {
                windows_core::link!("user32.dll" "system" fn SetWindowTextW(hwnd : super::super::Foundation::HWND, lpstring : windows_core::PCWSTR) -> windows_core::BOOL);
                unsafe { SetWindowTextW(hwnd, lpstring.param().abi()).ok() }
            }
            #[inline]
            pub unsafe fn ShowWindow(hwnd: super::super::Foundation::HWND, ncmdshow: SHOW_WINDOW_CMD) -> windows_core::BOOL {
                windows_core::link!("user32.dll" "system" fn ShowWindow(hwnd : super::super::Foundation::HWND, ncmdshow : SHOW_WINDOW_CMD) -> windows_core::BOOL);
                unsafe { ShowWindow(hwnd, ncmdshow) }
            }
            #[inline]
            pub unsafe fn SystemParametersInfoW(uiaction: SYSTEM_PARAMETERS_INFO_ACTION, uiparam: u32, pvparam: Option<*mut core::ffi::c_void>, fwinini: SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS) -> windows_core::Result<()> {
                windows_core::link!("user32.dll" "system" fn SystemParametersInfoW(uiaction : SYSTEM_PARAMETERS_INFO_ACTION, uiparam : u32, pvparam : *mut core::ffi::c_void, fwinini : SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS) -> windows_core::BOOL);
                unsafe { SystemParametersInfoW(uiaction, uiparam, pvparam.unwrap_or(core::mem::zeroed()) as _, fwinini).ok() }
            }
            pub type TIMERPROC = Option<unsafe extern "system" fn(param0: super::super::Foundation::HWND, param1: u32, param2: usize, param3: u32)>;
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct TPMPARAMS {
                pub cbSize: u32,
                pub rcExclude: super::super::Foundation::RECT,
            }
            pub const TPM_NONOTIFY: TRACK_POPUP_MENU_FLAGS = TRACK_POPUP_MENU_FLAGS(128);
            pub const TPM_RETURNCMD: TRACK_POPUP_MENU_FLAGS = TRACK_POPUP_MENU_FLAGS(256);
            pub const TPM_RIGHTBUTTON: TRACK_POPUP_MENU_FLAGS = TRACK_POPUP_MENU_FLAGS(2);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct TRACK_POPUP_MENU_FLAGS(pub u32);
            impl TRACK_POPUP_MENU_FLAGS {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for TRACK_POPUP_MENU_FLAGS {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for TRACK_POPUP_MENU_FLAGS {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for TRACK_POPUP_MENU_FLAGS {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for TRACK_POPUP_MENU_FLAGS {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for TRACK_POPUP_MENU_FLAGS {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            #[inline]
            pub unsafe fn TrackPopupMenuEx(hmenu: HMENU, uflags: u32, x: i32, y: i32, hwnd: super::super::Foundation::HWND, lptpm: Option<*const TPMPARAMS>) -> windows_core::BOOL {
                windows_core::link!("user32.dll" "system" fn TrackPopupMenuEx(hmenu : HMENU, uflags : u32, x : i32, y : i32, hwnd : super::super::Foundation::HWND, lptpm : *const TPMPARAMS) -> windows_core::BOOL);
                unsafe { TrackPopupMenuEx(hmenu, uflags, x, y, hwnd, lptpm.unwrap_or(core::mem::zeroed()) as _) }
            }
            #[inline]
            pub unsafe fn TranslateMessage(lpmsg: *const MSG) -> windows_core::BOOL {
                windows_core::link!("user32.dll" "system" fn TranslateMessage(lpmsg : *const MSG) -> windows_core::BOOL);
                unsafe { TranslateMessage(lpmsg) }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct WINDOW_EX_STYLE(pub u32);
            impl WINDOW_EX_STYLE {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for WINDOW_EX_STYLE {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for WINDOW_EX_STYLE {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for WINDOW_EX_STYLE {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for WINDOW_EX_STYLE {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for WINDOW_EX_STYLE {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct WINDOW_LONG_PTR_INDEX(pub i32);
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct WINDOW_STYLE(pub u32);
            impl WINDOW_STYLE {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for WINDOW_STYLE {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for WINDOW_STYLE {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for WINDOW_STYLE {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for WINDOW_STYLE {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for WINDOW_STYLE {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            pub const WMSZ_BOTTOM: u32 = 6;
            pub const WMSZ_TOP: u32 = 3;
            pub const WM_ACTIVATE: u32 = 6;
            pub const WM_APP: u32 = 32768;
            pub const WM_CAPTURECHANGED: u32 = 533;
            pub const WM_CHAR: u32 = 258;
            pub const WM_CLIPBOARDUPDATE: u32 = 797;
            pub const WM_CLOSE: u32 = 16;
            pub const WM_CONTEXTMENU: u32 = 123;
            pub const WM_COPYDATA: u32 = 74;
            pub const WM_DESTROY: u32 = 2;
            pub const WM_DPICHANGED: u32 = 736;
            pub const WM_DROPFILES: u32 = 563;
            pub const WM_ENTERSIZEMOVE: u32 = 561;
            pub const WM_ERASEBKGND: u32 = 20;
            pub const WM_EXITSIZEMOVE: u32 = 562;
            pub const WM_GESTURE: u32 = 281;
            pub const WM_GESTURENOTIFY: u32 = 282;
            pub const WM_GETMINMAXINFO: u32 = 36;
            pub const WM_HOTKEY: u32 = 786;
            pub const WM_IME_COMPOSITION: u32 = 271;
            pub const WM_IME_ENDCOMPOSITION: u32 = 270;
            pub const WM_IME_SETCONTEXT: u32 = 641;
            pub const WM_IME_STARTCOMPOSITION: u32 = 269;
            pub const WM_INPUT: u32 = 255;
            pub const WM_KEYDOWN: u32 = 256;
            pub const WM_KEYUP: u32 = 257;
            pub const WM_KILLFOCUS: u32 = 8;
            pub const WM_LBUTTONDBLCLK: u32 = 515;
            pub const WM_LBUTTONDOWN: u32 = 513;
            pub const WM_LBUTTONUP: u32 = 514;
            pub const WM_MOUSEACTIVATE: u32 = 33;
            pub const WM_MOUSEMOVE: u32 = 512;
            pub const WM_MOUSEWHEEL: u32 = 522;
            pub const WM_NCACTIVATE: u32 = 134;
            pub const WM_NCCALCSIZE: u32 = 131;
            pub const WM_NCHITTEST: u32 = 132;
            pub const WM_NCLBUTTONDOWN: u32 = 161;
            pub const WM_NULL: u32 = 0;
            pub const WM_PAINT: u32 = 15;
            pub const WM_QUIT: u32 = 18;
            pub const WM_RBUTTONUP: u32 = 517;
            pub const WM_SETCURSOR: u32 = 32;
            pub const WM_SETFOCUS: u32 = 7;
            pub const WM_SETTINGCHANGE: u32 = 26;
            pub const WM_SIZE: u32 = 5;
            pub const WM_SIZING: u32 = 532;
            pub const WM_SYSCHAR: u32 = 262;
            pub const WM_SYSCOLORCHANGE: u32 = 21;
            pub const WM_SYSKEYDOWN: u32 = 260;
            pub const WM_SYSKEYUP: u32 = 261;
            pub const WM_THEMECHANGED: u32 = 794;
            pub const WM_TIMER: u32 = 275;
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default)]
            pub struct WNDCLASSW {
                pub style: WNDCLASS_STYLES,
                pub lpfnWndProc: WNDPROC,
                pub cbClsExtra: i32,
                pub cbWndExtra: i32,
                pub hInstance: super::super::Foundation::HINSTANCE,
                pub hIcon: HICON,
                pub hCursor: HCURSOR,
                pub hbrBackground: super::super::Graphics::Gdi::HBRUSH,
                pub lpszMenuName: windows_core::PCWSTR,
                pub lpszClassName: windows_core::PCWSTR,
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct WNDCLASS_STYLES(pub u32);
            impl WNDCLASS_STYLES {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for WNDCLASS_STYLES {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for WNDCLASS_STYLES {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for WNDCLASS_STYLES {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for WNDCLASS_STYLES {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for WNDCLASS_STYLES {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            pub type WNDENUMPROC = Option<unsafe extern "system" fn(param0: super::super::Foundation::HWND, param1: super::super::Foundation::LPARAM) -> windows_core::BOOL>;
            pub type WNDPROC = Option<unsafe extern "system" fn(param0: super::super::Foundation::HWND, param1: u32, param2: super::super::Foundation::WPARAM, param3: super::super::Foundation::LPARAM) -> super::super::Foundation::LRESULT>;
            pub const WS_EX_TOOLWINDOW: WINDOW_EX_STYLE = WINDOW_EX_STYLE(128);
            pub const WS_EX_TOPMOST: WINDOW_EX_STYLE = WINDOW_EX_STYLE(8);
            pub const WS_EX_TRANSPARENT: WINDOW_EX_STYLE = WINDOW_EX_STYLE(32);
            pub const WS_OVERLAPPEDWINDOW: WINDOW_STYLE = WINDOW_STYLE(13565952);
            pub const WS_POPUP: WINDOW_STYLE = WINDOW_STYLE(2147483648);
            pub const WS_THICKFRAME: WINDOW_STYLE = WINDOW_STYLE(262144);
            #[inline]
            pub unsafe fn WindowFromPoint(point: super::super::Foundation::POINT) -> super::super::Foundation::HWND {
                windows_core::link!("user32.dll" "system" fn WindowFromPoint(point : super::super::Foundation::POINT) -> super::super::Foundation::HWND);
                unsafe { WindowFromPoint(point) }
            }
        }
    }
}
