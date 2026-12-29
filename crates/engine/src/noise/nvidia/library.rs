//! Ligação com a `NVAudioEffects.dll`, aberta só quando o filtro é usado.

use std::{
    env,
    ffi::{c_char, c_int, c_uint, c_void, CStr, CString},
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    ptr::null_mut,
    sync::{Mutex, PoisonError},
};

use windows_sys::Win32::{
    Foundation::HMODULE,
    System::LibraryLoader::{
        GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_DEFAULT_DIRS,
        LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR,
    },
};

use super::super::{Voice, BLOCK};
use crate::frame::SAMPLE_RATE;

const LIBRARY: &str = "NVAudioEffects.dll";
const MODEL: &str = r"models\denoiser_48k.trtpkg";
/// O nome mudou na versão 3 do componente.
const BLOCK_SIZE_PARAMETERS: [&CStr; 2] =
    [c"num_input_samples_per_frame", c"num_samples_per_input_frame"];
const SUCCESS: c_int = 0;

type Handle = *mut c_void;
type Create = unsafe extern "C" fn(*const c_char, *mut Handle) -> c_int;
type OnHandle = unsafe extern "C" fn(Handle) -> c_int;
type SetU32 = unsafe extern "C" fn(Handle, *const c_char, c_uint) -> c_int;
type SetFloat = unsafe extern "C" fn(Handle, *const c_char, f32) -> c_int;
type SetString = unsafe extern "C" fn(Handle, *const c_char, *const c_char) -> c_int;
type GetU32 = unsafe extern "C" fn(Handle, *const c_char, *mut c_uint) -> c_int;
type Run =
    unsafe extern "C" fn(Handle, *const *const f32, *const *mut f32, c_uint, c_uint) -> c_int;

#[derive(Clone, Copy)]
struct Library {
    create: Create,
    destroy: OnHandle,
    set_u32: SetU32,
    set_float: SetFloat,
    set_string: SetString,
    get_u32: GetU32,
    load: OnHandle,
    run: Run,
}

/// Fica aberta até o app fechar. Uma falha não fica guardada: o componente pode ser instalado com o
/// Telstar aberto. A trava também impede duas aberturas ao mesmo tempo.
static LIBRARY_SLOT: Mutex<Option<Library>> = Mutex::new(None);

/// Um filtro aberto, para uma voz.
pub struct Effect {
    library: Library,
    handle: Handle,
}

// SAFETY: o componente aceita abrir numa linha e usar em outra; só não aceita duas ao mesmo tempo,
// e `run` exige acesso exclusivo.
unsafe impl Send for Effect {}

pub fn is_installed() -> bool {
    folder().is_some()
}

fn folder() -> Option<PathBuf> {
    // A variável só aparece para programas abertos depois da instalação.
    let chosen = env::var_os("NVAFX_SDK_DIR").map(PathBuf::from);
    let default = env::var_os("ProgramFiles")
        .map(|root| Path::new(&root).join(r"NVIDIA Corporation\NVIDIA Audio Effects SDK"));
    chosen.into_iter().chain(default).find(|folder| folder.join(LIBRARY).is_file())
}

impl Library {
    fn open(folder: &Path) -> Result<Self, String> {
        let path: Vec<u16> = folder.join(LIBRARY).as_os_str().encode_wide().chain([0]).collect();
        let flags = LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS;
        // SAFETY: `path` termina em zero e vive durante a chamada.
        let module = unsafe { LoadLibraryExW(path.as_ptr(), null_mut(), flags) };
        if module.is_null() {
            return Err(format!("{LIBRARY} não abriu: {}", std::io::Error::last_os_error()));
        }
        // SAFETY: os tipos são os do cabeçalho público do componente, e o módulo nunca é fechado.
        unsafe {
            Ok(Self {
                create: function(module, c"NvAFX_CreateEffect")?,
                destroy: function(module, c"NvAFX_DestroyEffect")?,
                set_u32: function(module, c"NvAFX_SetU32")?,
                set_float: function(module, c"NvAFX_SetFloat")?,
                set_string: function(module, c"NvAFX_SetString")?,
                get_u32: function(module, c"NvAFX_GetU32")?,
                load: function(module, c"NvAFX_Load")?,
                run: function(module, c"NvAFX_Run")?,
            })
        }
    }
}

/// # Safety
///
/// `F` precisa ser o tipo da função `name`.
unsafe fn function<F: Copy>(module: HMODULE, name: &CStr) -> Result<F, String> {
    const { assert!(size_of::<F>() == size_of::<usize>()) };
    // SAFETY: `name` termina em zero, e quem chama garante que `F` é um ponteiro para essa função.
    unsafe {
        let address = GetProcAddress(module, name.as_ptr().cast())
            .ok_or_else(|| format!("falta {name:?} em {LIBRARY}"))?;
        Ok(std::mem::transmute_copy(&address))
    }
}

impl Effect {
    pub fn open() -> Result<Self, String> {
        let folder = folder().ok_or("o componente não está instalado")?;
        let mut slot = LIBRARY_SLOT.lock().unwrap_or_else(PoisonError::into_inner);
        let library = match *slot {
            Some(library) => library,
            None => *slot.insert(Library::open(&folder)?),
        };
        let mut handle = null_mut();
        // SAFETY: o nome termina em zero e `handle` recebe o filtro criado.
        check("criar", unsafe { (library.create)(c"denoiser".as_ptr(), &mut handle) })?;
        // Daqui em diante, uma falha fecha o filtro.
        let effect = Self { library, handle };
        effect.configure(&folder.join(MODEL))?;
        Ok(effect)
    }

    fn configure(&self, model: &Path) -> Result<(), String> {
        let model = model.to_str().and_then(|path| CString::new(path).ok());
        let model = model.ok_or("o caminho do componente tem caracteres inválidos")?;
        let (library, handle) = (&self.library, self.handle);
        // SAFETY: o filtro está aberto e todos os textos terminam em zero.
        unsafe {
            let set_model = library.set_string;
            check("modelo", set_model(handle, c"model_path".as_ptr(), model.as_ptr()))?;
            let rate = SAMPLE_RATE as c_uint;
            check("taxa", (library.set_u32)(handle, c"input_sample_rate".as_ptr(), rate))?;
            // A intensidade é a do Telstar, que devolve parte da voz original depois.
            check("força", (library.set_float)(handle, c"intensity_ratio".as_ptr(), 1.0))?;
            check("carregar", (library.load)(handle))?;
        }
        let mut block_size = 0;
        let is_known = BLOCK_SIZE_PARAMETERS.iter().any(|name| {
            // SAFETY: como acima; `block_size` vive durante a chamada.
            unsafe { (library.get_u32)(handle, name.as_ptr(), &mut block_size) == SUCCESS }
        });
        if !is_known || block_size as usize != BLOCK {
            return Err(format!("o filtro usa blocos de {block_size} amostras, e não de {BLOCK}"));
        }
        Ok(())
    }

    pub fn run(&mut self, input: &Voice) -> Result<Voice, String> {
        let mut output = [0.0; BLOCK];
        let (inputs, outputs) = ([input.as_ptr()], [output.as_mut_ptr()]);
        // SAFETY: um canal de `BLOCK` amostras em cada ponta, vivas durante a chamada.
        let status = unsafe {
            let run = self.library.run;
            run(self.handle, inputs.as_ptr(), outputs.as_ptr(), BLOCK as c_uint, 1)
        };
        check("processar", status)?;
        Ok(output.map(crate::frame::sanitize))
    }

    /// O fechamento acontece ao soltar o filtro, também quando ele falha ao abrir.
    pub fn close(self) {}
}

impl Drop for Effect {
    fn drop(&mut self) {
        // SAFETY: o filtro foi criado por esta biblioteca e só é fechado aqui.
        unsafe { (self.library.destroy)(self.handle) };
    }
}

fn check(step: &str, status: c_int) -> Result<(), String> {
    match status {
        SUCCESS => Ok(()),
        11..=13 => Err(format!("a placa de vídeo não serve para o filtro ({step}: {status})")),
        _ => Err(format!("erro {status} do componente ({step})")),
    }
}
