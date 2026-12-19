import { Image, signal, Text, View } from "nsh";
import { Button, IconButton } from "nsh-m3";
import { icon, row, Section } from "../shared";

export function IconButtonPage() {
  const count = signal(0);
  const square = signal(false);
  return (
    <>
      <Section title="Variants">
        <View style={row}>
          {(["filled", "tonal", "outlined", "elevated", "text"] as const).map((variant) => (
            <View style={{ alignItems: "center", gap: 8 }}>
              <IconButton accessibilityLabel={variant} variant={variant} shape={square() ? "square" : "round"}>
                <Image {...icon("icon")} />
              </IconButton>
              <Text class="text-m3-on-surface-variant">{variant}</Text>
            </View>
          ))}
        </View>
        <View style={row}>
          <Button variant="outlined" label={square() ? "Use round" : "Use square"} onPress={() => square.set(!square())} />
        </View>
      </Section>
      <Section title="Counter">
        <View style={row}>
          <IconButton variant="tonal" size={44} accessibilityLabel="Decrease" onPress={() => count.update((n) => n - 1)}>
            <Image {...icon("remove")} />
          </IconButton>
          <Button label="Reset count" variant="text" onPress={() => count.set(0)}>
            <Text>{() => "Count " + count()}</Text>
          </Button>
          <IconButton variant="tonal" size={44} accessibilityLabel="Increase" onPress={() => count.update((n) => n + 1)}>
            <Image {...icon("add")} />
          </IconButton>
        </View>
      </Section>
      <Section title="States">
        <View style={row}>
          <IconButton accessibilityLabel="Disabled" variant="filled" disabled><Image {...icon("add")} /></IconButton>
          <IconButton accessibilityLabel="Loading" variant="tonal" loading><Image {...icon("reset")} /></IconButton>
        </View>
      </Section>
    </>
  );
}
