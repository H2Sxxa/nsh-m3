import { createMotion, LayoutAnimation, signal, Text, View } from "nsh";
import {
  Button, Icon, M3, Shape,
  type MaterialShape, type MotionToken, type TypographyToken,
} from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function TypographyPage() {
  const roles = ["display", "headline", "title", "body", "label"] as const;
  return (
    <>
      {roles.map((role) => (
        <Section title={role[0].toUpperCase() + role.slice(1)}>
          {(["Large", "Medium", "Small"] as const).map((size) => {
            const baseline: TypographyToken = `${role}${size}`;
            const emphasized: TypographyToken = `${role}${size}Emphasized`;
            const baseStyle = M3.typography(baseline);
            const emphStyle = M3.typography(emphasized);
            return (
              <View style={{ ...row, gap: 24, alignItems: "flex-start" }}>
                <View style={{ flexGrow: 1, flexBasis: 220, gap: 4 }}>
                  <Text style={baseStyle}>Aa {size}</Text>
                  <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
                    {baseline} · {baseStyle.fontSize} / {baseStyle.lineHeight} · {baseStyle.fontWeight}
                  </Text>
                </View>
                <View style={{ flexGrow: 1, flexBasis: 220, gap: 4 }}>
                  <Text style={emphStyle}>Aa {size}</Text>
                  <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
                    {emphasized} · {emphStyle.fontSize} / {emphStyle.lineHeight} · {emphStyle.fontWeight}
                  </Text>
                </View>
              </View>
            );
          })}
        </Section>
      ))}
    </>
  );
}

const MATERIAL_SHAPES: readonly MaterialShape[] = [
  "circle", "square", "slanted", "arch", "fan", "arrow", "semiCircle",
  "oval", "pill", "triangle", "diamond", "clamShell", "pentagon", "gem",
  "sunny", "verySunny", "cookie4Sided", "cookie6Sided", "cookie7Sided",
  "cookie9Sided", "cookie12Sided", "ghostish", "clover4Leaf", "clover8Leaf",
  "burst", "softBurst", "boom", "softBoom", "flower", "puffy", "puffyDiamond",
  "pixelCircle", "pixelTriangle", "bun", "heart",
];

export function ShapesPage() {
  const selected = signal<MaterialShape>("softBurst");
  const shapes = [
    "none", "extraSmall", "small", "medium", "large", "largeIncreased",
    "extraLarge", "extraLargeIncreased", "extraExtraLarge", "full",
  ] as const;
  return (
    <>
      <Section
        title="M3 Expressive 35 Shapes & Morphing"
        description="Click any shape below to morph the preview with M3E DefaultSpatial spring physics."
        code={() =>
          `<Shape shape="${selected()}" size={112} containerColor="primaryContainer" contentColor="onPrimaryContainer">\n  <Icon source={outlined.STAR} size={36} />\n</Shape>`
        }
      >
        <View style={{ alignItems: "center", gap: 12, paddingVertical: 8 }}>
          <Shape shape={selected()} size={112} containerColor="primaryContainer" contentColor="onPrimaryContainer">
            <Icon source={outlined.STAR} size={36} />
          </Shape>
          <Text style={M3.typography("titleMediumEmphasized")}>{selected()}</Text>
        </View>
        <View style={{ ...row, gap: 10 }}>
          {MATERIAL_SHAPES.map((name) => (
            <View
              onPress={() => selected.set(name)}
              class={selected() === name ? "bg-m3-secondary-container" : "bg-m3-surface-container-low hover:bg-m3-surface-container"}
              style={{
                width: 92, paddingVertical: 10, paddingHorizontal: 6,
                borderRadius: 16, alignItems: "center", gap: 6,
              }}
            >
              <Shape
                shape={name}
                size={44}
                containerColor={selected() === name ? "primary" : "secondaryContainer"}
                contentColor={selected() === name ? "onPrimary" : "onSecondaryContainer"}
              />
              <Text
                class={selected() === name ? "text-m3-on-secondary-container" : "text-m3-on-surface-variant"}
                style={{ ...M3.typography("labelSmall"), textAlign: "center", numberOfLines: 1 }}
              >
                {name}
              </Text>
            </View>
          ))}
        </View>
      </Section>

      <Section
        title="Corner scale"
        code={`<Card shape="large">...</Card>\n// Radius helper:\nM3.radius("extraLarge", 112)`}
      >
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
    </>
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
  const expanded = signal(false);

  function toggleLayout() {
    LayoutAnimation.configureNext(M3.layoutSpring("defaultSpatial"));
    expanded.set(!expanded());
  }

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
      <Section
        title="LayoutAnimation"
        code={`LayoutAnimation.configureNext(M3.layoutSpring("defaultSpatial"));\nexpanded.set(!expanded());`}
      >
        <View style={{ gap: 12 }}>
          <View style={{ ...row, gap: 12 }}>
            <Button label="Toggle details" variant="tonal" onPress={toggleLayout} />
          </View>
          <View
            class="bg-m3-surface-container-high"
            style={{
              padding: 16,
              borderRadius: 16,
              gap: 8,
              overflow: "hidden",
            }}
          >
            <Text style={M3.typography("titleSmall")}>M3.layoutSpring("defaultSpatial")</Text>
            <If when={expanded()}>
              <View style={{ gap: 6 }}>
                <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
                  Position and size updates use Material 3 Expressive spatial spring physics, while appearing and disappearing content fades with easeOut.
                </Text>
                <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
                  Notice how the sibling card below glides smoothly with the same spring curve.
                </Text>
              </View>
            </If>
          </View>
          <View
            class="bg-m3-surface-container"
            style={{
              padding: 14,
              borderRadius: 16,
            }}
          >
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
              Sibling card — shifts smoothly during layout spring updates.
            </Text>
          </View>
        </View>
      </Section>
    </>
  );
}
