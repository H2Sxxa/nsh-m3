import { signal, Text, View } from "nsh";
import { Icon, Button, Card, M3 } from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function CardPage() {
  const radius = signal(16);
  const elevation = signal(3.5);
  return (
    <>
      <Section title="Variants">
        <View style={row}>
          {(["filled", "elevated", "outlined"] as const).map((variant) => (
            <Card variant={variant} style={{ flexGrow: 1, flexBasis: 168, gap: 24, padding: 20 }}>
              <Icon source={outlined.CREDIT_CARD} size={28} />
              <Text style={M3.typography("titleMedium")}>{variant[0].toUpperCase() + variant.slice(1)}</Text>
            </Card>
          ))}
        </View>
      </Section>
      <Section title="Corners and elevation">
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
