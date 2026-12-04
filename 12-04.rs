pub fn validate_credentials(username: &str, password: &str) -> Result<User, AuthError> {
    let user = database::find_user(username)?;

    if user.password_hash == hash_password(password) {
        Ok(user)
    } else {
        Err(AuthError::InvalidCredentials)
    }
}
