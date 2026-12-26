//! Las paredes que pone cada sistema. Por fuera, el jefe; por dentro, el obrero.
use std::io;
use std::process::Child;

/// Un «objeto de trabajo» de Windows. Al soltarlo, muere lo que tenga dentro.
#[cfg(windows)]
pub struct Jaula(std::os::windows::io::OwnedHandle);

#[cfg(windows)]
pub fn por_fuera(hijo: &Child, memoria: u64) -> io::Result<Jaula> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::System::JobObjects::*;
    // SAFETY: sin nombre ni atributos; el resultado se comprueba antes de usarlo.
    let mango = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if mango.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: es válido, acaba de crearse y nadie más lo cierra.
    let jaula = Jaula(unsafe { OwnedHandle::from_raw_handle(mango) });

    let mut limites = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limites.ProcessMemoryLimit = usize::try_from(memoria).unwrap_or(usize::MAX);
    limites.BasicLimitInformation.ActiveProcessLimit = 1; // no puede lanzar otros
    limites.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY
        | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
        | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: los dos mangos viven durante las llamadas, y el tamaño es el del struct.
    let bien = unsafe {
        SetInformationJobObject(
            jaula.0.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&raw const limites).cast(),
            size_of_val(&limites) as u32,
        ) != 0
            && AssignProcessToJobObject(jaula.0.as_raw_handle(), hijo.as_raw_handle()) != 0
    };
    if bien {
        Ok(jaula)
    } else {
        Err(io::Error::last_os_error())
    }
}

/// En los demás sistemas las paredes las levanta el propio obrero.
#[cfg(not(windows))]
pub struct Jaula;

#[cfg(not(windows))]
pub fn por_fuera(_: &Child, _: u64) -> io::Result<Jaula> {
    Ok(Jaula)
}

#[cfg(target_os = "linux")]
pub fn por_dentro(memoria: u64) -> io::Result<String> {
    use landlock::{
        ABI, Access, AccessFs, AccessNet, CompatLevel, Compatible, Ruleset, RulesetAttr,
        RulesetStatus,
    };
    use rustix::process::{Resource, Rlimit, setrlimit};
    let tope = Rlimit {
        current: Some(memoria),
        maximum: Some(memoria),
    };
    setrlimit(Resource::As, tope)?;
    setrlimit(
        Resource::Core,
        Rlimit {
            current: Some(0),
            maximum: Some(0),
        },
    )?;
    // Todos los permisos de archivos y de red, y ninguna excepción.
    let encerrar = || {
        Ruleset::default()
            .set_compatibility(CompatLevel::BestEffort)
            .handle_access(AccessFs::from_all(ABI::V5))?
            .handle_access(AccessNet::from_all(ABI::V5))?
            .create()?
            .restrict_self()
    };
    let estado = encerrar().map_err(io::Error::other)?;
    Ok(match estado.ruleset {
        RulesetStatus::FullyEnforced => "memoria, archivos y red",
        RulesetStatus::PartiallyEnforced => "memoria, y archivos o red en parte",
        RulesetStatus::NotEnforced => "solo memoria",
    }
    .into())
}

#[cfg(not(target_os = "linux"))]
pub fn por_dentro(_: u64) -> io::Result<String> {
    Ok("las que pone el jefe: memoria y vida".into())
}
