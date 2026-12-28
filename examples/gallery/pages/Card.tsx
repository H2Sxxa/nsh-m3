import { signal, Text, View } from "nsh";
import { Icon, Button, Card, M3 } from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function CardPage() {
  const radius = signal(16);
  const elevation = signal(3.5);
  const clicks = signal(0);
  const lastCard = signal("None");
  return (
    <>
      <Section
        title="Variants"
        code={`<Card variant="filled" style={{ padding: 20 }}>...</Card>\n<Card variant="elevated" style={{ padding: 20 }}>...</Card>\n<Card variant="outlined" style={{ padding: 20 }}>...</Card>`}
      >
        <View style={row}>
          {(["filled", "elevated", "outlined"] as const).map((variant) => (
            <Card variant={variant} style={{ flexGrow: 1, flexBasis: 168, gap: 24, padding: 20 }}>
              <Icon source={outlined.CREDIT_CARD} size={28} />
              <Text style={M3.typography("titleMedium")}>{variant[0].toUpperCase() + variant.slice(1)}</Text>
            </Card>
          ))}
        </View>
      </Section>
      <Section
        title="Clickable cards (M3)"
        code={() =>
          `<Card variant="elevated" clickable onPress={() => {}} style={{ padding: 20 }}>...</Card>\n<Card variant="outlined" clickable disabled style={{ padding: 20 }}>...</Card>`
        }
      >
        <View style={row}>
          {(["filled", "elevated", "outlined"] as const).map((variant) => (
            <Card
              variant={variant}
              clickable
              accessibilityLabel={`Clickable ${variant} card`}
              onPress={() => {
                clicks.set(clicks() + 1);
                lastCard.set(variant);
              }}
              style={{ flexGrow: 1, flexBasis: 160, gap: 16, padding: 20 }}
            >
              <Icon source={outlined.TOUCH_APP} size={24} />
              <View style={{ gap: 4 }}>
                <Text style={M3.typography("titleMedium")}>{variant[0].toUpperCase() + variant.slice(1)}</Text>
                <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
                  Hover lift & ripple
                </Text>
              </View>
            </Card>
          ))}
          <Card
            variant="outlined"
            clickable
            disabled
            accessibilityLabel="Disabled card"
            style={{ flexGrow: 1, flexBasis: 160, gap: 16, padding: 20 }}
          >
            <Icon source={outlined.BLOCK} size={24} />
            <View style={{ gap: 4 }}>
              <Text style={M3.typography("titleMedium")}>Disabled</Text>
              <Text style={M3.typography("bodySmall")}>Non-interactive</Text>
            </View>
          </Card>
        </View>
        <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
          {() => `Clicks: ${clicks()} · Last pressed: ${lastCard()}`}
        </Text>
      </Section>
      <Section
        title="Corners and elevation"
        code={() =>
          `<Card variant="elevated" radius={${radius()}} elevation={${elevation()}} style={{ padding: 28 }}>\n  <Text style={M3.typography("titleLarge")}>Radius ${radius()}</Text>\n  <Text>Elevation ${elevation()}</Text>\n</Card>`
        }
      >
        <Card variant="elevated" radius={radius()} elevation={elevation()} style={{ padding: 28, gap: 8 }}>
          <Text style={M3.typography("titleLarge")}>{() => "Radius " + radius()}</Text>
          <Text>{() => "Elevation " + elevation()}</Text>
        </Card>
        <View style={row}>
          {[0, 12, 16, 28].map((value) => (
            <Button label={"Radius " + value} variant={radius() === value ? "filled" : "outlined"} onPress={() => radius.set(value)} />
          ))}
        </View>
        <View style={row}>
          {[0, 1, 3.5, 6, 12].map((value) => (
            <Button label={"Lift " + value} variant={elevation() === value ? "tonal" : "text"} onPress={() => elevation.set(value)} />
          ))}
        </View>
      </Section>
    </>
  );
}
