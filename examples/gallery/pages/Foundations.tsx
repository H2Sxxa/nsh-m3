import { createMotion, Text, View } from "nsh";
import { Button, M3, type MotionToken, type TypographyToken } from "nsh-m3";
import { row, Section } from "../shared";

export function TypographyPage() {
  const roles = ["display", "headline", "title", "body", "label"] as const;
  return (
    <>
      {roles.map((role) => (
        <Section title={role[0].toUpperCase() + role.slice(1)}>
          {(["Large", "Medium", "Small"] as const).map((size) => {
            const name: TypographyToken = `${role}${size}`;
            const style = M3.typography(name);
            return (
              <View style={{ gap: 4 }}>
                <Text style={style}>Aa {size}</Text>
                <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
                  {name} · {style.fontSize} / {style.lineHeight} · {style.fontWeight}
                </Text>
              </View>
            );
          })}
        </Section>
      ))}
    </>
  );
}

export function ShapesPage() {
  const shapes = [
    "none", "extraSmall", "small", "medium", "large", "largeIncreased",
    "extraLarge", "extraLargeIncreased", "extraExtraLarge", "full",
  ] as const;
  return (
    <Section title="Corner scale">
      <View style={row}>
        {shapes.map((shape) => (
          <View style={{ flexGrow: 1, flexBasis: 160, gap: 8, alignItems: "center" }}>
            <View class="bg-m3-primary-container" style={{
              width: 144, height: 112, borderRadius: M3.radius(shape, 112),
              alignItems: "center", justifyContent: "center",
            }}>
              <Text class="text-m3-on-primary-container" style={M3.typography("titleLarge")}>
                {M3.radius(shape, 112)}
              </Text>
            </View>
            <Text>{shape}</Text>
          </View>
        ))}
      </View>
    </Section>
  );
}

function MotionSample(props: { name: MotionToken; channel: "translateX" | "opacity" }) {
  const motion = createMotion();
  let atEnd = false;
  function play() {
    atEnd = !atEnd;
    const spring = M3.motion(props.name);
    if (props.channel === "translateX") {
      return motion.translateX.spring(atEnd ? 112 : 0, spring);
    }
    return motion.opacity.spring(atEnd ? 0.15 : 1, spring);
  }
  return (
    <View style={{ ...row, justifyContent: "space-between" }}>
      <Button label={props.name} variant="tonal" onPress={play} />
      <View class="bg-m3-surface-container-highest" style={{ width: 152, padding: 4, borderRadius: 20 }}>
        <View class="bg-m3-primary" style={{ ...motion.style, width: 32, height: 32, borderRadius: 16 }} />
      </View>
    </View>
  );
}

export function MotionPage() {
  return (
    <>
      <Section title="Spatial">
        {(["fastSpatial", "defaultSpatial", "slowSpatial"] as const).map((name) => (
          <MotionSample name={name} channel="translateX" />
        ))}
      </Section>
      <Section title="Effects">
        {(["fastEffects", "defaultEffects", "slowEffects"] as const).map((name) => (
          <MotionSample name={name} channel="opacity" />
        ))}
      </Section>
    </>
  );
}
