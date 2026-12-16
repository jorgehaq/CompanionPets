//! Arranque con Windows (RF-028, Q-03): alta/baja en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
//! Sin permisos de administrador y reversible: al desactivar la entrada se BORRA (no queda huérfana).

/// Nombre del valor en la clave `Run` (D29: CompanionPets).
pub const VALOR: &str = "CompanionPets";
/// Clave de inicio de sesión del usuario.
pub const CLAVE_RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

/// Ruta del ejecutable actual entre comillas, tal como va en `Run`.
pub fn ruta_valor() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| format!("no se pudo leer la ruta del ejecutable: {e}"))?;
    Ok(format!("\"{}\"", exe.display()))
}

#[cfg(windows)]
mod so {
    use super::{CLAVE_RUN, VALOR};
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
    use winreg::RegKey;

    pub fn leer() -> bool {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(CLAVE_RUN, KEY_READ)
            .and_then(|k| k.get_value::<String, _>(VALOR))
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false)
    }

    pub fn escribir(datos: &str) -> Result<(), String> {
        let clave = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(CLAVE_RUN, KEY_WRITE)
            .map_err(|e| format!("sin permiso para escribir en HKCU\\{CLAVE_RUN}: {e}"))?;
        clave.set_value(VALOR, &datos.to_string()).map_err(|e| format!("no se pudo escribir la entrada: {e}"))
    }

    pub fn borrar() -> Result<(), String> {
        let clave = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(CLAVE_RUN, KEY_WRITE)
            .map_err(|e| format!("sin permiso para escribir en HKCU\\{CLAVE_RUN}: {e}"))?;
        match clave.delete_value(VALOR) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("no se pudo borrar la entrada: {e}")),
        }
    }
}

#[cfg(not(windows))]
mod so {
    pub fn leer() -> bool {
        false
    }
    pub fn escribir(_datos: &str) -> Result<(), String> {
        Err("el arranque con Windows solo existe en Windows".into())
    }
    pub fn borrar() -> Result<(), String> {
        Err("el arranque con Windows solo existe en Windows".into())
    }
}

/// Estado real del SO: `true` si existe la entrada `Run` con la ruta del `.exe`.
pub fn leer_so() -> bool {
    so::leer()
}

/// Activa o desactiva la entrada `Run` y devuelve el estado REAL tras aplicarlo.
/// Si activar falla o la verificación no coincide, se revierte y se devuelve el error.
pub fn aplicar(activar: bool) -> Result<bool, String> {
    if activar {
        let datos = ruta_valor()?;
        so::escribir(&datos)?;
        if so::leer() {
            Ok(true)
        } else {
            let _ = so::borrar();
            Err("la entrada no apareció en Run tras escribirla".into())
        }
    } else {
        so::borrar()?;
        if so::leer() {
            let _ = so::escribir(&ruta_valor()?);
            Err("la entrada sigue en Run tras borrarla".into())
        } else {
            Ok(false)
        }
    }
}
