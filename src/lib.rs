#[cfg(not(target_os = "macos"))]
#[cfg(feature = "metal")]
compile_error!("feature \"metal\" is supported only on macOS");

#[cfg(test)]
pub mod test {
    
}
