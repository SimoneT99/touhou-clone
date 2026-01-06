use bevy::{prelude::*};
use crate::demo::Bullets::{Bridging::BridgingData, components::{Bullet, ComponentAccumulator, PositionAccumulator}};


pub(super) fn bridge_absolute_movement(
    bridge_query: Query<(&mut PositionAccumulator, &mut Transform, &BridgingData), With<Bullet>>,
) {
    for (mut accumulator, mut transform, bridging_matrix) in bridge_query {

        //Canonical space to -> Local space
        let local_vector = bridging_matrix.get_local_point(accumulator.get_position());
        print!("Bridging absolute movement, canonical point: {:?} -> local point: {:?}\n", accumulator.get_position(), local_vector);

        let mut transformed_vector = local_vector.extend(0.0);
        if bridging_matrix.get_ignore_scale() == false {
            transformed_vector = transform.scale*transformed_vector;
        }
        if bridging_matrix.get_ignore_rotation() == false {
            transformed_vector = transform.rotation*transformed_vector;
        }

        transform.translation.x = transformed_vector.x + accumulator.get_original_position().x;
        transform.translation.y = transformed_vector.y + accumulator.get_original_position().y;

        accumulator.reset();
    }
}


pub(super) fn bridge_relative_movement(
    bridge_query: Query<(&mut ComponentAccumulator, &mut Transform, &BridgingData), With<Bullet>>) {
    for (mut accumulator, mut transform, bridging_matrix) in bridge_query {

        let local_vector = bridging_matrix.get_local_vector(accumulator.get_result());


        let mut transformed_vector = local_vector.extend(0.0);
        if bridging_matrix.get_ignore_scale() == false {
            transformed_vector = transform.scale*transformed_vector;
        }
        if bridging_matrix.get_ignore_rotation() == false {
            transformed_vector = transform.rotation*transformed_vector;
        }

        transform.translation.x += transformed_vector.x;
        transform.translation.y += transformed_vector.y;

        accumulator.set_to_zero();
    }
}
