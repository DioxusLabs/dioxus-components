use dioxus::prelude::*;
use dioxus_primitives::slider::{self, RangeSliderProps, SliderProps};

#[css_module("/src/components/slider/style.css")]
struct Styles;

#[component]
pub fn Slider(props: SliderProps) -> Element {
    rsx! {
        slider::Slider {
            class: Styles::dx_slider,
            value: props.value,
            default_value: props.default_value,
            min: props.min,
            max: props.max,
            step: props.step,
            disabled: props.disabled,
            horizontal: props.horizontal,
            inverted: props.inverted,
            on_value_change: props.on_value_change,
            label: props.label,
            attributes: props.attributes,
            slider::SliderTrack { class: Styles::dx_slider_track,
                slider::SliderRange { class: Styles::dx_slider_range }
                slider::SliderThumb { class: Styles::dx_slider_thumb }
            }
        }
    }
}

#[component]
pub fn RangeSlider(props: RangeSliderProps) -> Element {
    rsx! {
        slider::RangeSlider {
            class: Styles::dx_slider,
            value: props.value,
            default_value: props.default_value,
            min: props.min,
            max: props.max,
            step: props.step,
            disabled: props.disabled,
            horizontal: props.horizontal,
            inverted: props.inverted,
            on_value_change: props.on_value_change,
            label: props.label,
            attributes: props.attributes,
            slider::SliderTrack { class: Styles::dx_slider_track,
                slider::SliderRange { class: Styles::dx_slider_range }
                slider::SliderThumb { class: Styles::dx_slider_thumb, index: 0usize }
                slider::SliderThumb { class: Styles::dx_slider_thumb, index: 1usize }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::components::slider::variants::{dynamic_range, main, range};
    use dioxus::prelude::*;
    use dioxus_test::{
        by_name, by_role,
        matchers::{attribute, eq, len, some},
        render, DocumentTester, Result, Role,
    };

    const DEMO_SLIDER: &str = "Demo Slider";
    const RANGE_SLIDER: &str = "Range Slider";
    const DYNAMIC_RANGE_SLIDER: &str = "Dynamic Range Slider";

    /// Asserts that the `index`th thumb of the slider named `name` has the given ARIA attribute.
    async fn expect_thumb_attribute(
        tester: &DocumentTester,
        name: &'static str,
        index: usize,
        attribute_name: &str,
        expected: &str,
    ) -> Result<()> {
        tester
            .query_all(by_role(Role::Slider).having_name(eq(name)))
            .nth(index)
            .expect(attribute(attribute_name, some(eq(expected))))
            .await
    }

    async fn focus_thumb(tester: &DocumentTester, name: &'static str, index: usize) -> Result<()> {
        tester
            .query_all(by_role(Role::Slider).having_name(eq(name)))
            .nth(index)
            .focus()
            .await
    }

    fn press(tester: &DocumentTester, key: NamedKey, modifiers: Modifiers) -> Result<()> {
        tester.key_down(Key::Named(key), modifiers)
    }

    fn press_repeatedly(tester: &DocumentTester, key: NamedKey, count: usize) -> Result<()> {
        for _ in 0..count {
            press(tester, key.clone(), Modifiers::empty())?;
        }
        Ok(())
    }

    #[dioxus_test::test]
    async fn slider_initially_has_its_default_value() -> Result<()> {
        let tester = render(main::Demo);

        expect_thumb_attribute(&tester, DEMO_SLIDER, 0, "aria-valuenow", "50").await
    }

    #[dioxus_test::test]
    async fn shift_arrow_right_increases_the_value_by_ten_steps() -> Result<()> {
        let tester = render(main::Demo);
        focus_thumb(&tester, DEMO_SLIDER, 0).await?;

        press(&tester, NamedKey::ArrowRight, Modifiers::SHIFT)?;

        expect_thumb_attribute(&tester, DEMO_SLIDER, 0, "aria-valuenow", "60").await
    }

    #[dioxus_test::test]
    async fn repeated_shift_arrow_right_keeps_increasing_the_value() -> Result<()> {
        let tester = render(main::Demo);
        focus_thumb(&tester, DEMO_SLIDER, 0).await?;

        press(&tester, NamedKey::ArrowRight, Modifiers::SHIFT)?;
        press(&tester, NamedKey::ArrowRight, Modifiers::SHIFT)?;

        expect_thumb_attribute(&tester, DEMO_SLIDER, 0, "aria-valuenow", "70").await
    }

    #[dioxus_test::test]
    async fn shift_arrow_left_decreases_the_value_by_ten_steps() -> Result<()> {
        let tester = render(main::Demo);
        focus_thumb(&tester, DEMO_SLIDER, 0).await?;

        press(&tester, NamedKey::ArrowLeft, Modifiers::SHIFT)?;

        expect_thumb_attribute(&tester, DEMO_SLIDER, 0, "aria-valuenow", "40").await
    }

    #[dioxus_test::test]
    async fn arrow_left_decreases_the_value_by_one_step() -> Result<()> {
        let tester = render(main::Demo);
        focus_thumb(&tester, DEMO_SLIDER, 0).await?;

        press(&tester, NamedKey::ArrowLeft, Modifiers::empty())?;

        expect_thumb_attribute(&tester, DEMO_SLIDER, 0, "aria-valuenow", "49").await
    }

    #[dioxus_test::test]
    async fn arrow_right_increases_the_value_by_one_step() -> Result<()> {
        let tester = render(main::Demo);
        focus_thumb(&tester, DEMO_SLIDER, 0).await?;

        press(&tester, NamedKey::ArrowRight, Modifiers::empty())?;

        expect_thumb_attribute(&tester, DEMO_SLIDER, 0, "aria-valuenow", "51").await
    }

    #[dioxus_test::test]
    async fn dynamic_range_slider_initially_spans_zero_to_one_hundred() -> Result<()> {
        let tester = render(dynamic_range::Demo);

        expect_thumb_attribute(&tester, DYNAMIC_RANGE_SLIDER, 0, "aria-valuemin", "0").await?;
        expect_thumb_attribute(&tester, DYNAMIC_RANGE_SLIDER, 0, "aria-valuemax", "100").await
    }

    #[dioxus_test::test]
    async fn switching_to_absolute_mode_changes_the_maximum_to_one_thousand() -> Result<()> {
        let tester = render(dynamic_range::Demo);

        // Blitz exposes `role="switch"` buttons as `Role::Button`, so query by name only.
        tester.query(by_name(eq("Percentage"))).click().await?;

        expect_thumb_attribute(&tester, DYNAMIC_RANGE_SLIDER, 0, "aria-valuemin", "0").await?;
        expect_thumb_attribute(&tester, DYNAMIC_RANGE_SLIDER, 0, "aria-valuemax", "1000").await
    }

    #[dioxus_test::test]
    async fn switching_back_to_percentage_mode_restores_the_maximum_of_one_hundred() -> Result<()> {
        let tester = render(dynamic_range::Demo);
        let mode_switch = by_name(eq("Percentage"));
        tester.query(mode_switch.clone()).click().await?;
        expect_thumb_attribute(&tester, DYNAMIC_RANGE_SLIDER, 0, "aria-valuemax", "1000").await?;

        tester.query(mode_switch).click().await?;

        expect_thumb_attribute(&tester, DYNAMIC_RANGE_SLIDER, 0, "aria-valuemin", "0").await?;
        expect_thumb_attribute(&tester, DYNAMIC_RANGE_SLIDER, 0, "aria-valuemax", "100").await
    }

    #[dioxus_test::test]
    async fn range_slider_has_two_thumbs() -> Result<()> {
        let tester = render(range::Demo);

        tester
            .query_all(by_role(Role::Slider).having_name(eq(RANGE_SLIDER)))
            .expect(len(eq(2)))
            .await
    }

    #[dioxus_test::test]
    async fn range_slider_thumbs_initially_have_their_default_values() -> Result<()> {
        let tester = render(range::Demo);

        expect_thumb_attribute(&tester, RANGE_SLIDER, 0, "aria-valuenow", "20").await?;
        expect_thumb_attribute(&tester, RANGE_SLIDER, 1, "aria-valuenow", "80").await
    }

    #[dioxus_test::test]
    async fn range_slider_thumbs_are_bounded_by_each_other() -> Result<()> {
        let tester = render(range::Demo);

        expect_thumb_attribute(&tester, RANGE_SLIDER, 0, "aria-valuemax", "80").await?;
        expect_thumb_attribute(&tester, RANGE_SLIDER, 1, "aria-valuemin", "20").await
    }

    #[dioxus_test::test]
    async fn arrow_right_moves_the_first_range_thumb_by_one_step() -> Result<()> {
        let tester = render(range::Demo);
        focus_thumb(&tester, RANGE_SLIDER, 0).await?;

        press(&tester, NamedKey::ArrowRight, Modifiers::empty())?;

        expect_thumb_attribute(&tester, RANGE_SLIDER, 0, "aria-valuenow", "21").await
    }

    #[dioxus_test::test]
    async fn first_range_thumb_stops_at_the_second_thumb() -> Result<()> {
        let tester = render(range::Demo);
        focus_thumb(&tester, RANGE_SLIDER, 0).await?;

        press_repeatedly(&tester, NamedKey::ArrowRight, 200)?;

        expect_thumb_attribute(&tester, RANGE_SLIDER, 0, "aria-valuenow", "80").await?;
        expect_thumb_attribute(&tester, RANGE_SLIDER, 1, "aria-valuenow", "80").await
    }

    #[dioxus_test::test]
    async fn second_range_thumb_lower_bound_follows_the_first_thumb() -> Result<()> {
        let tester = render(range::Demo);
        focus_thumb(&tester, RANGE_SLIDER, 0).await?;

        press_repeatedly(&tester, NamedKey::ArrowRight, 200)?;

        expect_thumb_attribute(&tester, RANGE_SLIDER, 1, "aria-valuemin", "80").await
    }

    #[dioxus_test::test]
    async fn collided_range_thumbs_allow_the_second_thumb_to_move_up() -> Result<()> {
        let tester = render(range::Demo);
        focus_thumb(&tester, RANGE_SLIDER, 0).await?;
        press_repeatedly(&tester, NamedKey::ArrowRight, 200)?;
        focus_thumb(&tester, RANGE_SLIDER, 1).await?;

        press(&tester, NamedKey::ArrowRight, Modifiers::empty())?;

        expect_thumb_attribute(&tester, RANGE_SLIDER, 1, "aria-valuenow", "81").await?;
        expect_thumb_attribute(&tester, RANGE_SLIDER, 0, "aria-valuemax", "81").await
    }

    #[dioxus_test::test]
    async fn collided_range_thumbs_allow_the_first_thumb_to_move_down() -> Result<()> {
        let tester = render(range::Demo);
        focus_thumb(&tester, RANGE_SLIDER, 0).await?;
        press_repeatedly(&tester, NamedKey::ArrowRight, 200)?;

        press(&tester, NamedKey::ArrowLeft, Modifiers::empty())?;

        expect_thumb_attribute(&tester, RANGE_SLIDER, 0, "aria-valuenow", "79").await?;
        expect_thumb_attribute(&tester, RANGE_SLIDER, 1, "aria-valuemin", "79").await
    }
}
