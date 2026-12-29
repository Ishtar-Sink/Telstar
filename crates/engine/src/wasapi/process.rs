//! Consultas ao Windows sobre os processos vivos.

use std::{cell::RefCell, collections::HashMap, io, path::Path, ptr};

use windows_sys::{
    core::PCWSTR,
    w,
    Win32::{
        Foundation::{CloseHandle, FILETIME, HANDLE, INVALID_HANDLE_VALUE},
        Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW},
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
                TH32CS_SNAPPROCESS,
            },
            RemoteDesktop::ProcessIdToSessionId,
            Threading::{
                GetProcessTimes, OpenProcess, QueryFullProcessImageNameW,
                PROCESS_QUERY_LIMITED_INFORMATION,
            },
        },
    },
};

use crate::{
    capture_plan::{ProcessId, ProcessInfo, ProcessKey, ProcessTable},
    system_sounds,
};

/// Fecha o identificador ao sair de escopo.
struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        // SAFETY: o identificador é válido, pertence só a este valor e é fechado uma única vez.
        unsafe { CloseHandle(self.0) };
    }
}

/// Retrato dos processos vivos.
pub struct ProcessSnapshot {
    entries: HashMap<ProcessId, (ProcessId, String)>,
    /// Consultar a criação exige abrir cada processo, então só acontece para quem interessa.
    started_at: RefCell<HashMap<ProcessId, u64>>,
}

impl ProcessSnapshot {
    pub fn take() -> io::Result<Self> {
        // SAFETY: a chamada não recebe ponteiros.
        let handle = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if handle == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let snapshot = OwnedHandle(handle);
        let mut entry =
            PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut entries = HashMap::new();
        // SAFETY: o retrato está aberto e `entry` tem `dwSize` preenchido, como a API exige.
        let mut has_entry = unsafe { Process32FirstW(snapshot.0, &mut entry) } != 0;
        while has_entry {
            let executable = from_wide(&entry.szExeFile).to_lowercase();
            entries.insert(entry.th32ProcessID, (entry.th32ParentProcessID, executable));
            // SAFETY: as mesmas condições da primeira leitura.
            has_entry = unsafe { Process32NextW(snapshot.0, &mut entry) } != 0;
        }
        Ok(Self { entries, started_at: RefCell::default() })
    }
}

impl ProcessTable for ProcessSnapshot {
    fn get(&self, id: ProcessId) -> Option<ProcessInfo> {
        let (parent, executable) = self.entries.get(&id)?;
        let started_at = *self
            .started_at
            .borrow_mut()
            .entry(id)
            .or_insert_with(|| creation_time(id).unwrap_or(0));
        Some(ProcessInfo {
            key: ProcessKey { id, started_at },
            parent: *parent,
            executable: executable.clone(),
        })
    }

    /// Com dois usuários conectados, os processos do outro têm os mesmos nomes.
    fn find(&self, matches: impl Fn(&str) -> bool) -> Vec<ProcessId> {
        let own_session = login_session(std::process::id());
        self.entries
            .iter()
            .filter(|(_, (_, executable))| matches(executable))
            .map(|(id, _)| *id)
            .filter(|id| login_session(*id) == own_session)
            .collect()
    }
}

/// Nome para mostrar: a descrição gravada no executável ou, sem ela, o nome do arquivo.
pub fn display_name(process: &ProcessInfo) -> String {
    if system_sounds::is_host(&process.executable) {
        return system_sounds::DISPLAY_NAME.into();
    }
    image_path(process.key.id)
        .and_then(|path| file_description(&path))
        .unwrap_or_else(|| file_stem(&process.executable))
}

/// Caminho do executável de um programa aberto, terminado em zero.
pub fn image_path_of(executable: &str) -> Option<Vec<u16>> {
    let processes = ProcessSnapshot::take().ok()?;
    processes.find(|name| name == executable).into_iter().find_map(image_path)
}

fn file_stem(executable: &str) -> String {
    let stem = Path::new(executable).file_stem().and_then(|stem| stem.to_str());
    stem.unwrap_or(executable).into()
}

fn open(id: ProcessId) -> Option<OwnedHandle> {
    // SAFETY: a chamada não recebe ponteiros; o resultado nulo é tratado.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id) };
    (!handle.is_null()).then_some(OwnedHandle(handle))
}

/// Sessão de uso do Windows em que o processo roda.
fn login_session(id: ProcessId) -> Option<u32> {
    let mut session = 0;
    // SAFETY: `session` é um destino válido durante a chamada.
    let succeeded = unsafe { ProcessIdToSessionId(id, &mut session) };
    (succeeded != 0).then_some(session)
}

fn creation_time(id: ProcessId) -> Option<u64> {
    let process = open(id)?;
    let [mut created, mut exited, mut kernel, mut user] = [FILETIME::default(); 4];
    // SAFETY: o processo está aberto com permissão de consulta e os quatro destinos são válidos.
    let succeeded =
        unsafe { GetProcessTimes(process.0, &mut created, &mut exited, &mut kernel, &mut user) };
    (succeeded != 0)
        .then(|| u64::from(created.dwHighDateTime) << 32 | u64::from(created.dwLowDateTime))
}

/// Caminho completo do executável, terminado em zero.
fn image_path(id: ProcessId) -> Option<Vec<u16>> {
    let process = open(id)?;
    let mut path = vec![0u16; 1024];
    let mut length = path.len() as u32;
    // SAFETY: `path` tem `length` posições, e a API escreve no máximo isso.
    let succeeded =
        unsafe { QueryFullProcessImageNameW(process.0, 0, path.as_mut_ptr(), &mut length) };
    if succeeded == 0 {
        return None;
    }
    path.truncate(length as usize);
    path.push(0);
    Some(path)
}

fn file_description(path: &[u16]) -> Option<String> {
    let block = version_block(path)?;
    let translation = query_version(&block, w!("\\VarFileInfo\\Translation"))
        .filter(|words| words.len() >= 2)
        .map_or((0x0409, 0x04b0), |words| (words[0], words[1]));
    let key =
        format!("\\StringFileInfo\\{:04x}{:04x}\\FileDescription\0", translation.0, translation.1);
    let key: Vec<u16> = key.encode_utf16().collect();
    let description = from_wide(query_version(&block, key.as_ptr())?);
    let description = description.trim();
    (!description.is_empty()).then(|| description.into())
}

/// Informações de versão do arquivo. Em `u32` para garantir o alinhamento que a API espera.
fn version_block(path: &[u16]) -> Option<Vec<u32>> {
    // SAFETY: `path` termina em zero; a API aceita o segundo ponteiro nulo.
    let size = unsafe { GetFileVersionInfoSizeW(path.as_ptr(), ptr::null_mut()) };
    if size == 0 {
        return None;
    }
    let mut block = vec![0u32; (size as usize).div_ceil(4)];
    // SAFETY: `block` tem pelo menos `size` bytes e `path` termina em zero.
    let succeeded =
        unsafe { GetFileVersionInfoW(path.as_ptr(), 0, size, block.as_mut_ptr().cast()) };
    (succeeded != 0).then_some(block)
}

/// Lê um valor do bloco como palavras de 16 bits. `key` precisa terminar em zero.
fn query_version(block: &[u32], key: PCWSTR) -> Option<&[u16]> {
    let mut value = ptr::null_mut();
    let mut length = 0;
    // SAFETY: `block` foi preenchido por `GetFileVersionInfoW`, `key` termina em zero e os destinos
    // são válidos.
    let succeeded = unsafe { VerQueryValueW(block.as_ptr().cast(), key, &mut value, &mut length) };
    if succeeded == 0 || value.is_null() || length == 0 {
        return None;
    }
    // A API conta textos em caracteres e dados binários em bytes. Tratar tudo como bytes no caso da
    // tradução e limitar pelo fim do bloco evita ler além dele.
    let start = value as usize - block.as_ptr() as usize;
    let available = (size_of_val(block).checked_sub(start)?) / size_of::<u16>();
    // SAFETY: a API devolve um ponteiro para dentro de `block`, alinhado a 16 bits, e o tamanho foi
    // limitado ao que resta do bloco, que vive tanto quanto o retorno.
    Some(unsafe { std::slice::from_raw_parts(value.cast(), available.min(length as usize)) })
}

fn from_wide(text: &[u16]) -> String {
    let end = text.iter().position(|unit| *unit == 0).unwrap_or(text.len());
    String::from_utf16_lossy(&text[..end])
}
