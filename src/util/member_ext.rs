use twilight_model::id::Id;
use twilight_model::id::marker::UserMarker;

pub trait MemberExt {
    fn get_user() -> Id<UserMarker>;
}
