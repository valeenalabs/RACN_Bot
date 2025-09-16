use twilight_cache_inmemory::{model::ComputedInteractionMember, CacheableMember};
use twilight_model::{
	application::interaction::InteractionMember,
	gateway::payload::incoming::MemberUpdate,
	guild::{Member, PartialMember},
	id::{
		marker::{RoleMarker, UserMarker},
		Id
	},
	util::{ImageHash, Timestamp}
};


#[derive(Clone, Debug, PartialEq)]
pub struct MinimalCachedMember {
	pub user_id: Id<UserMarker>,
	pub roles: Vec<Id<RoleMarker>>,
	pub avatar: Option<ImageHash>,
}

impl From<Member> for MinimalCachedMember {
	fn from(value: Member) -> Self {
		todo!()
	}
}

impl PartialEq<Member> for MinimalCachedMember {
	fn eq(&self, other: &twilight_model::guild::Member) -> bool {
		todo!()
	}
}

impl PartialEq<PartialMember> for MinimalCachedMember {
	fn eq(&self, other: &PartialMember) -> bool {
		todo!()
	}
}

impl PartialEq<InteractionMember> for MinimalCachedMember {
	fn eq(&self, other: &InteractionMember) -> bool {
		todo!()
	}
}

impl From<ComputedInteractionMember> for MinimalCachedMember {
	fn from(value: ComputedInteractionMember) -> Self {
		todo!()
	}
}

impl From<(Id<UserMarker>, PartialMember)> for MinimalCachedMember {
	fn from(value: (Id<UserMarker>, PartialMember)) -> Self {
		todo!()
	}
}

impl CacheableMember for MinimalCachedMember {
	fn roles(&self) -> &[Id<RoleMarker>] {
		todo!()
	}

	fn avatar(&self) -> Option<ImageHash> {
		todo!()
	}

	fn deaf(&self) -> Option<bool> {
		todo!()
	}

	fn mute(&self) -> Option<bool> {
		todo!()
	}

	fn update_with_member_update(&mut self, member_update: &MemberUpdate) {
		todo!()
	}
}