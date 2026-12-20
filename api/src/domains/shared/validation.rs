use crate::errors::AppError;

pub fn validate_not_empty(value: &str, field: &str) -> Result<(), AppError> {
    if value.trim().is_empty() {
        return Err(AppError::BadRequest(format!("{field} cannot be empty")));
    }

    Ok(())
}

pub fn validate_email(value: &str) -> Result<(), AppError> {
    validate_not_empty(value, "Email")?;

    if !value.contains('@') {
        return Err(AppError::BadRequest("Email must contain @".into()));
    }

    Ok(())
}

pub fn validate_password(value: &str) -> Result<(), AppError> {
    if value.len() < 8 {
        return Err(AppError::BadRequest(
            "Password must be at least 8 characters long".into(),
        ));
    }

    Ok(())
}

pub fn validate_range(value: f64, min: f64, max: f64, field: &str) -> Result<(), AppError> {
    if !(min..=max).contains(&value) {
        return Err(AppError::BadRequest(format!(
            "{field} must be between {min} and {max}"
        )));
    }

    Ok(())
}

pub fn validate_latitude(value: f64) -> Result<(), AppError> {
    validate_range(value, -90.0, 90.0, "Latitude")
}

pub fn validate_longitude(value: f64) -> Result<(), AppError> {
    validate_range(value, -180.0, 180.0, "Longitude")
}
