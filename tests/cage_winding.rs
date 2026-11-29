use std::num::NonZeroU16;

use stem_winding::prelude::*;

const ONE: NonZeroU16 = NonZeroU16::MIN;

#[test]
fn test_cage_winding_properties() {
    let cage_winding = SquirrelCageWinding::from(SquirrelCageMinimalBuilder {
        slots: 18.try_into().expect("not zero"),
        pole_pairs: ONE,
    });
    assert_eq!(cage_winding.base_winding_count().get(), 1);
    assert_eq!(cage_winding.slots().get(), 18);
    assert_eq!(cage_winding.phases().get(), 18);
    assert_eq!(
        cage_winding.series_turns_per_phase(ONE),
        num::rational::Ratio::new_raw(1, 2)
    );
    assert_eq!(cage_winding.turns_at(Zone::new(2, 0)), 1);

    assert_eq!(cage_winding.phase_at(Zone::new(2, 0)), 3);
    assert_eq!(cage_winding.phase_at(Zone::new(3, 0)), 4);
}

#[test]
fn test_air_gap_leakage_factor() {
    let winding = SquirrelCageWinding::new(SquirrelCageMinimalBuilder {
        slots: 14.try_into().expect("not zero"),
        pole_pairs: ONE,
    })
    .expect("infallible");
    assert_eq!(winding.phases().get(), 14);
    assert_eq!(winding.base_winding_count().get(), 1);
    assert_eq!(
        winding.series_turns_per_phase(ONE),
        num::rational::Ratio::new(1, 2)
    );
    approxim::assert_abs_diff_eq!(
        0.01696,
        winding.air_gap_leakage_factor(NonZeroU16::MIN),
        epsilon = 0.0001
    );

    let winding = SquirrelCageWinding::from(SquirrelCageMinimalBuilder {
        slots: 28.try_into().expect("not zero"),
        pole_pairs: 2.try_into().expect("not zero"),
    });
    assert_eq!(winding.phases().get(), 28);
    assert_eq!(winding.base_winding_count().get(), 1);
    assert_eq!(
        winding.series_turns_per_phase(ONE),
        num::rational::Ratio::new(1, 2)
    );
    approxim::assert_abs_diff_eq!(
        0.01696,
        winding.air_gap_leakage_factor(NonZeroU16::MIN),
        epsilon = 0.0001
    );

    let winding = SquirrelCageWinding::from(SquirrelCageMinimalBuilder {
        slots: 56.try_into().expect("not zero"),
        pole_pairs: 4.try_into().expect("not zero"),
    });
    assert_eq!(winding.phases().get(), 56);
    assert_eq!(winding.base_winding_count().get(), 1);
    assert_eq!(
        winding.series_turns_per_phase(ONE),
        num::rational::Ratio::new(1, 2)
    );
    approxim::assert_abs_diff_eq!(
        0.01696,
        winding.air_gap_leakage_factor(NonZeroU16::MIN),
        epsilon = 0.0001
    );
}

#[cfg(feature = "serde")]
mod serde_tests {

    use super::*;
    use indoc::indoc;

    #[test]
    fn test_serialize_and_deserialize() {
        let winding =
            SquirrelCageWinding::new_minimal(28.try_into().unwrap(), 2.try_into().unwrap());

        let string = serde_yaml::to_string(&winding).expect("can be serialized");
        let winding_de: SquirrelCageWinding =
            serde_yaml::from_str(&string).expect("can be deserialized");

        assert_eq!(winding.slots(), winding_de.slots());
        assert_eq!(winding.layers(), winding_de.layers());
        assert_eq!(winding.pole_pairs(), winding_de.pole_pairs());
        assert_eq!(winding.winding_table(true), winding_de.winding_table(true));
    }

    #[test]
    fn test_deserialize_failed_to_create_winding_table() {
        // Fails no slots have been given
        let yaml = indoc! {"
            ---
            slots: 0
            pole_pairs: 1
            "};

        assert!(serde_yaml::from_str::<SquirrelCageWinding>(yaml).is_err());
    }

    #[test]
    fn test_serialize() {
        let winding = SquirrelCageWinding::from(SquirrelCageMinimalBuilder {
            slots: 14.try_into().expect("not zero"),
            pole_pairs: 1.try_into().expect("not zero"),
        });
        let _ = serde_yaml::to_string(&winding).unwrap();
    }

    #[test]
    fn test_deserialize_min() {
        // Minimal winding
        let yaml = indoc! {"
            ---
            slots: 28
            pole_pairs: 2
            "};

        let winding: SquirrelCageWinding = serde_yaml::from_str(yaml).unwrap();
        approxim::assert_abs_diff_eq!(
            1.0,
            winding.winding_factor(ONE, SpatialOrder::Electrical(1)),
            epsilon = 1e-6
        );
    }

    #[test]
    fn test_deserialize() {
        {
            let yaml = indoc! {"
            ---
            slots: 28
            pole_pairs: 2
            end_winding_leakage_coefficient: 0.25
            wire:
                RoundWire:
                    outer_diameter: 1e-3
                    inner_diameter: 0.0
                    insulation_thickness: 0.0
                    conductor_material:
                        name: Copper
                        relative_permeability: 1.0
            end_ring_width: 10e-3
            end_ring_height: 10e-3
            consider_current_displacement: true
            "};

            let winding: SquirrelCageWinding = serde_yaml::from_str(yaml).unwrap();

            approxim::assert_abs_diff_eq!(
                1.0,
                winding.winding_factor(ONE, SpatialOrder::Electrical(1)),
                epsilon = 1e-6
            );
            assert_eq!(0.25, winding.end_winding_leakage_coefficient());
        }

        {
            let yaml = indoc! {"
            ---
            slots: 28
            pole_pairs: 2
            end_winding_leakage_coefficient: 0.35
            wire:
                RectangularWire:
                    conductor_material:
                        name: Copper
                        relative_permeability: 1.0
                    height: 5.5e-3
                    width: 6.7e-3
                    insulation_thickness: 0.0
            end_ring_width: 11e-3
            end_ring_height: 11.2e-3
            consider_current_displacement: true
            "};

            let winding: SquirrelCageWinding = serde_yaml::from_str(yaml).unwrap();

            approxim::assert_abs_diff_eq!(
                1.0,
                winding.winding_factor(ONE, SpatialOrder::Electrical(1)),
                epsilon = 1e-6
            );
            assert_eq!(0.35, winding.end_winding_leakage_coefficient());
        }
    }
}

#[cfg(feature = "stem_core")]
mod stem_core_tests {

    use std::str::FromStr;
    use std::sync::Arc;

    use stem_winding::var_quantity::unary::FirstOrderTaylor;

    use super::*;

    #[test]
    fn test_properties() {
        let copper = {
            let mut material = Material::default();
            material.electrical_resistivity = VarQuantity::new(
                FirstOrderTaylor::new(
                    DynQuantity::from_str("1 / 56 m/MS").expect("parseable"),
                    DynQuantity::from_str("0.393 % / K").expect("parseable"),
                    DynQuantity::from_str("20.0 °C").expect("parseable"),
                )
                .expect("units match"),
            )
            .expect("units match");
            material.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(8920.0).into());
            Arc::new(material)
        };

        let winding: SquirrelCageWinding = SquirrelCageBuilder {
            slots: 28.try_into().expect("not zero"),
            pole_pairs: 2.try_into().expect("not zero"),
            end_winding_leakage_coefficient: 0.35,
            wire: Arc::new(SffWire::new(copper, 1.0, 1.0).unwrap()),
            end_ring_width: Length::new::<millimeter>(11.0),
            end_ring_height: Length::new::<millimeter>(11.2),
            consider_current_displacement: true,
        }
        .try_into()
        .unwrap();

        let slot: SemiTrapezoidSlot = SemiTrapezoidWidthsAndHeightsBuilder {
            bottom_width: Length::new::<millimeter>(6.76),
            bottom_side_width: Length::new::<millimeter>(6.76),
            top_side_width: Length::new::<millimeter>(8.0),
            top_width: Length::new::<millimeter>(1.5),
            opening_width: Length::new::<millimeter>(1.5),
            bottom_height: Length::new::<millimeter>(0.0),
            side_height: Length::new::<millimeter>(6.79 - 0.75 - 0.5),
            top_height: Length::new::<millimeter>(0.5),
            opening_height: Length::new::<millimeter>(0.75),
            bottom_radius: Length::new::<millimeter>(0.0),
            bottom_side_radius: Length::new::<millimeter>(0.0),
            top_radius: Length::new::<millimeter>(0.0),
            top_side_radius: Length::new::<millimeter>(0.0),
            opening_radius: Length::new::<millimeter>(0.0),
            consider_tooth_tip_leakage: true,
        }
        .try_into()
        .unwrap();

        let core: RotCore = RotCoreBuilder {
            air_gap_radius: Length::new::<millimeter>(54.4),
            yoke_radius: Length::new::<millimeter>(19.0),
            axial_length: Length::new::<millimeter>(165.0),
            axial_coil_overhang: Length::new::<millimeter>(0.0),
            iron_fill_factor: 0.95,
            material: Arc::new(Material::default()),
            pole_pairs: 2.try_into().expect("not zero"),
            skew_angle: 0.0,
            air_gap: Box::new(SlottedAirGap {
                slots: 28.try_into().expect("not zero"),
                starts_in_slot_middle: true,
                carter_factor_model: CarterFactorModel::Bin12,
                slot: Arc::new(slot),
            }),
            flux_barrier: None,
        }
        .try_into()
        .expect("valid magnetic core");

        // Check the winding factor
        approxim::assert_abs_diff_eq!(
            winding.winding_factor(NonZeroU16::MIN, SpatialOrder::Electrical(1)),
            1.0,
            epsilon = 0.0001
        );

        for phase in 0..(winding.phases().get()) {
            let phase = NonZeroU16::new(phase + 1).expect("not zero");
            approxim::assert_abs_diff_eq!(
                winding
                    .resistance(CoreRef::Rot(&core), phase)
                    .eval(&[
                        ThermodynamicTemperature::new::<degree_celsius>(20.0).into(),
                        Frequency::new::<hertz>(0.0).into(),
                    ])
                    .get::<ohm>(),
                8.51814834e-5,
                epsilon = 1e-10
            );
            approxim::assert_abs_diff_eq!(
                winding
                    .resistance(CoreRef::Rot(&core), phase)
                    .eval(&[
                        ThermodynamicTemperature::new::<degree_celsius>(20.0).into(),
                        Frequency::new::<hertz>(50.0).into(),
                    ])
                    .get::<ohm>(),
                8.6414995e-5,
                epsilon = 1e-10
            );
            approxim::assert_abs_diff_eq!(
                winding
                    .resistance(CoreRef::Rot(&core), phase)
                    .eval(&[
                        ThermodynamicTemperature::new::<degree_celsius>(20.0).into(),
                        Frequency::new::<hertz>(200.0).into(),
                    ])
                    .get::<ohm>(),
                10.38810492e-5,
                epsilon = 1e-10
            );
            approxim::assert_abs_diff_eq!(
                winding
                    .resistance(CoreRef::Rot(&core), phase)
                    .eval(&[
                        ThermodynamicTemperature::new::<degree_celsius>(120.0).into(),
                        Frequency::new::<hertz>(0.0).into(),
                    ])
                    .get::<ohm>(),
                11.8657806e-5,
                epsilon = 1e-10
            );
        }

        // Volume and mass of the winding
        approxim::assert_abs_diff_eq!(
            winding
                .coil_properties_iter(CoreRef::Rot(&core))
                .map(|cp| cp.axial_volume())
                .sum::<Volume>()
                .get::<cubic_centimeter>(),
            199.862,
            epsilon = 1e-3
        );
        approxim::assert_abs_diff_eq!(
            winding
                .coil_properties_iter(CoreRef::Rot(&core))
                .map(|cp| cp.end_winding_volume())
                .sum::<Volume>()
                .get::<cubic_centimeter>(),
            151.102,
            epsilon = 1e-3
        );
        approxim::assert_abs_diff_eq!(
            winding
                .coil_properties_iter(CoreRef::Rot(&core))
                .map(|cp| cp.volume())
                .sum::<Volume>()
                .get::<cubic_centimeter>(),
            350.964,
            epsilon = 1e-3
        );
        approxim::assert_abs_diff_eq!(
            winding
                .coil_properties_iter(CoreRef::Rot(&core))
                .map(|cp| cp.volume() * cp.material().mass_density().eval(&[]))
                .sum::<Mass>()
                .get::<kilogram>(),
            3.13060,
            epsilon = 1e-3
        );

        // Inductances
        let c = &[
            ThermodynamicTemperature::new::<degree_celsius>(20.0).into(),
            Frequency::new::<hertz>(0.0).into(),
        ];
        let ag = Length::new::<millimeter>(0.6);

        approxim::assert_abs_diff_eq!(
            winding
                .end_winding_leakage_inductance(
                    CoreRef::Rot(&core),
                    NonZeroU16::MIN,
                    SpatialOrder::Electrical(1),
                    Default::default()
                )
                .eval(c)
                .get::<henry>(),
            2.43174385e-8,
            epsilon = 1e-14
        );
        approxim::assert_abs_diff_eq!(
            winding
                .air_gap_leakage_inductance(
                    CoreRef::Rot(&core),
                    NonZeroU16::MIN,
                    SpatialOrder::Electrical(1),
                    ag
                )
                .eval(c)
                .get::<henry>(),
            3.59059334e-7,
            epsilon = 1e-11
        );
        approxim::assert_abs_diff_eq!(
            winding
                .air_gap_inductance(
                    CoreRef::Rot(&core),
                    NonZeroU16::MIN,
                    SpatialOrder::Electrical(1),
                    ag
                )
                .eval(c)
                .get::<henry>(),
            2.153569e-5,
            epsilon = 1e-9
        );
        approxim::assert_abs_diff_eq!(
            winding
                .slot_leakage_inductance(
                    CoreRef::Rot(&core),
                    NonZeroU16::MIN,
                    SpatialOrder::Electrical(1),
                    ag,
                )
                .eval(c)
                .get::<henry>(),
            1.826912e-7,
            epsilon = 1e-12
        );
        approxim::assert_abs_diff_eq!(
            winding
                .main_inductance(
                    CoreRef::Rot(&core),
                    NonZeroU16::MIN,
                    SpatialOrder::Electrical(1),
                    ag
                )
                .eval(c)
                .get::<henry>(),
            2.117663e-5,
            epsilon = 1e-9
        );
        approxim::assert_abs_diff_eq!(
            winding
                .inductance(
                    CoreRef::Rot(&core),
                    NonZeroU16::MIN,
                    SpatialOrder::Electrical(1),
                    ag
                )
                .eval(c)
                .get::<henry>(),
            2.174271e-5,
            epsilon = 1e-9
        );

        let c = &[
            ThermodynamicTemperature::new::<degree_celsius>(20.0).into(),
            Frequency::new::<hertz>(50.0).into(),
        ];
        approxim::assert_abs_diff_eq!(
            winding
                .slot_leakage_inductance(
                    CoreRef::Rot(&core),
                    NonZeroU16::MIN,
                    SpatialOrder::Electrical(1),
                    ag
                )
                .eval(c)
                .get::<henry>(),
            1.8247066e-7,
            epsilon = 1e-12
        );
    }
}
