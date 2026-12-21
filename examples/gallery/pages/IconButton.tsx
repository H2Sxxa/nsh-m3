import { signal, Text, View } from "nsh";
import { Icon, Button, IconButton } from "nsh-m3";
import { filled, outlined, rounded, rounded_filled, sharp, sharp_filled } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function IconButtonPage() {
  const count = signal(0);
  const square = signal(false);
  return (
    <>
      <Section
        title="Variants"
        code={() =>
          `<IconButton\n  accessibilityLabel="Star"\n  variant="filled"\n  shape="${square() ? "square" : "round"}"\n>\n  <Icon source={outlined.STAR} />\n</IconButton>`
        }
      >
        <View style={row}>
          {(["filled", "tonal", "outlined", "elevated", "text"] as const).map((variant) => (
            <View style={{ alignItems: "center", gap: 8 }}>
              <IconButton accessibilityLabel={variant} variant={variant} shape={square() ? "square" : "round"}>
                <Icon source={outlined.STAR} />
              </IconButton>
              <Text class="text-m3-on-surface-variant">{variant}</Text>
            </View>
          ))}
        </View>
        <View style={row}>
          <Button variant="outlined" label={square() ? "Use round" : "Use square"} onPress={() => square.set(!square())} />
        </View>
      </Section>
      <Section
        title="Material Symbol sets"
        code={`<Icon source={outlined.STAR} size={28} />\n<Icon source={filled.STAR} size={28} />\n<Icon source={rounded.STAR} size={28} />\n<Icon source={sharp.STAR} size={28} />`}
      >
        <View style={row}>
          {([
            ["outlined", outlined.STAR],
            ["filled", filled.STAR],
            ["rounded", rounded.STAR],
            ["roundedFilled", rounded_filled.STAR],
            ["sharp", sharp.STAR],
            ["sharpFilled", sharp_filled.STAR],
          ] as const).map(([style, source]) => (
            <View style={{ alignItems: "center", gap: 8 }}>
              <Icon source={source} size={28} />
              <Text class="text-m3-on-surface-variant">{style}</Text>
            </View>
          ))}
        </View>
      </Section>
      <Section
        title="Icon colors"
        code={`<Icon source={outlined.CHECK_CIRCLE} size={24} color="primary" />\n<Icon source={outlined.ERROR} size={24} color="error" />\n<Icon source={outlined.VERIFIED} size={24} color="#34d399" />`}
      >
        <View style={{ ...row, gap: 20 }}>
          {([
            ["primary", outlined.STAR, "primary"],
            ["tertiary", outlined.AUTO_AWESOME, "tertiary"],
            ["error", outlined.ERROR, "error"],
            ["#34d399", outlined.CHECK_CIRCLE, "#34d399"],
            ["#f59e0b", outlined.WARNING, "#f59e0b"],
          ] as const).map(([label, source, color]) => (
            <View style={{ alignItems: "center", gap: 6 }}>
              <Icon source={source} size={26} color={color} />
              <Text class="text-m3-on-surface-variant">{label}</Text>
            </View>
          ))}
        </View>
      </Section>
      <Section
        title="Counter"
        code={() =>
          `<IconButton variant="tonal" size={44} accessibilityLabel="Increase" onPress={() => count.update((n) => n + 1)}>\n  <Icon source={outlined.ADD} />\n</IconButton>\n// Current count: ${count()}`
        }
      >
        <View style={row}>
          <IconButton variant="tonal" size={44} accessibilityLabel="Decrease" onPress={() => count.update((n) => n - 1)}>
            <Icon source={outlined.REMOVE} />
          </IconButton>
          <Button label="Reset count" variant="text" onPress={() => count.set(0)}>
            <Text>{() => "Count " + count()}</Text>
          </Button>
          <IconButton variant="tonal" size={44} accessibilityLabel="Increase" onPress={() => count.update((n) => n + 1)}>
            <Icon source={outlined.ADD} />
          </IconButton>
        </View>
      </Section>
      <Section
        title="States"
        code={`<IconButton accessibilityLabel="Disabled" variant="filled" disabled>\n  <Icon source={outlined.ADD} />\n</IconButton>\n<IconButton accessibilityLabel="Loading" variant="tonal" loading>\n  <Icon source={outlined.REFRESH} />\n</IconButton>`}
      >
        <View style={row}>
          <IconButton accessibilityLabel="Disabled" variant="filled" disabled><Icon source={outlined.ADD} /></IconButton>
          <IconButton accessibilityLabel="Loading" variant="tonal" loading><Icon source={outlined.REFRESH} /></IconButton>
        </View>
      </Section>
    </>
  );
}
