use anyhow::Result;
use twilight_model::id::Id;
use twilight_model::id::marker::UserMarker;
use twilight_model::user::User;

pub trait UserExt {
    fn get_roles(&self) -> Result<()>;
}

impl UserExt for User {
    fn get_roles(&self) -> Result<()> {
        todo!()
    }
}
