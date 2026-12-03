//! "Iniciar com o Windows": um valor na chave Run do registro do usuário
//! (`HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`).
//! Não precisa de administrador e só vale para o usuário atual.

use std::ffi::c_void;
use std::ptr::null_mut;

use crate::win32::*;

const CHAVE: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALOR: &str = "RoundedWindows";

/// Está configurado para iniciar com o Windows?
pub fn ativado() -> bool {
    let (chave, valor) = (texto_w(CHAVE), texto_w(VALOR));
    let mut tamanho: u32 = 0;
    // SAFETY: só pergunta se o valor existe (sem ler os dados).
    let erro = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, chave.as_ptr(), valor.as_ptr(), RRF_RT_REG_SZ, null_mut(), null_mut(), &mut tamanho)
    };
    erro == 0
}

/// Liga ou desliga. Retorna `true` se deu certo.
pub fn definir(ligar: bool) -> bool {
    let (chave, valor) = (texto_w(CHAVE), texto_w(VALOR));
    // SAFETY: textos terminados em zero; tamanho em bytes, com o zero final.
    unsafe {
        if ligar {
            let Ok(exe) = std::env::current_exe() else { return false };
            let comando = texto_w(&format!("\"{}\"", exe.display()));
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                chave.as_ptr(),
                valor.as_ptr(),
                REG_SZ,
                comando.as_ptr() as *const c_void,
                (comando.len() * 2) as u32,
            ) == 0
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, chave.as_ptr(), valor.as_ptr()) == 0
        }
    }
}
