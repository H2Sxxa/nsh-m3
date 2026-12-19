import {
  accentColor, cleanup, colorScheme, effect, Image, mount, Scroll, setColorScheme,
  setTheme, signal, Text, token, View,
} from "nsh";
import { Window } from "nsh/desktop";
import { Button, Card, IconButton, M3, ThemeProvider, type SchemeVariant, type ThemeProviderRef } from "nsh-m3";

const schemes: Record<SchemeVariant, string> = {
  tonalSpot: "Tonal spot",
  neutral: "Neutral",
  vibrant: "Vibrant",
  expressive: "Expressive",
  fidelity: "Fidelity",
};

const seeds = [
  ["System", null],
  ["Violet", "#6750a4"],
  ["Teal", "#008577"],
  ["Coral", "#d34d48"],
] as const;

const iconPaths = {
  add: "M5 12h14 M12 5v14",
  remove: "M5 12h14",
  reset: "M4 10a8 8 0 1 1 1 7 M4 4v6h6",
} as const;

function ActionIcon(props: { name: keyof typeof iconPaths }) {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">
    <path d="${iconPaths[props.name]}" fill="none" stroke="black" stroke-width="2"
      stroke-linecap="round" stroke-linejoin="round"/>
  </svg>`;
  return (
    <Image
      src={`data:image/svg+xml,${encodeURIComponent(svg)}`}
      style={{ width: "100%", height: "100%", tintColor: "currentColor" }}
    />
  );
}

function Gallery() {
  const dark = () => colorScheme() === "dark";
  const selected = signal("filled");
  const count = signal(0);
  const ripple = signal(true);
  let scope!: ThemeProviderRef;
  const seed = signal<string | null>(null);
  const scheme = signal<SchemeVariant>("tonalSpot");
  const contrast = signal(0);
  const row = { flexDirection: "row", flexWrap: "wrap", gap: 8, alignItems: "center" } as const;

  effect(() => {
    setTheme(M3.theme({
      seed: seed() ?? accentColor(),
      scheme: scheme(),
      contrast: contrast(),
    }));
  });
  cleanup(() => setTheme(null));

  return (
    <View class="flex-1 bg-m3-surface text-m3-on-surface">
      <Scroll
        style={{ flex: 1 }}
        contentStyle={{ flexGrow: 1, padding: 24, gap: 16, justifyContent: "center" }}
      >
        <View style={row}>
          <Text style={{ flex: 1, fontSize: 26, fontWeight: "600" }}>Buttons</Text>
          <Button
            variant="text"
            label={dark() ? "Light theme" : "Dark theme"}
            onPress={() => setColorScheme(dark() ? "light" : "dark")}
          />
        </View>
        <View style={row}>
          {(["filled", "elevated", "tonal", "outlined", "text"] as const).map((variant) => (
            <Button
              label={variant[0].toUpperCase() + variant.slice(1)}
              variant={variant}
              onPress={() => selected.set(variant)}
            />
          ))}
          <Button label="Disabled" disabled />
        </View>
        <Text style={{ color: token("m3-on-surface-variant") }}>
          {() => "Selected variant: " + selected()}
        </Text>
        <Text class="text-m3-primary" style={{ fontSize: 20, fontWeight: "600" }}>Theme</Text>
        <View style={row}>
          {seeds.map(([label, value]) => (
            <Button
              label={label}
              variant={seed() === value ? "filled" : "outlined"}
              onPress={() => seed.set(value)}
            />
          ))}
        </View>
        <View style={row}>
          {(Object.keys(schemes) as SchemeVariant[]).map((value) => (
            <Button
              label={schemes[value]}
              variant={scheme() === value ? "tonal" : "text"}
              onPress={() => scheme.set(value)}
            />
          ))}
        </View>
        <View style={row}>
          <Text>Contrast</Text>
          {(["Standard", "Medium", "High"] as const).map((label, index) => (
            <Button
              label={label}
              variant={contrast() === index / 2 ? "tonal" : "text"}
              onPress={() => contrast.set(index / 2)}
            />
          ))}
        </View>
        <Text style={M3.typography("titleLarge")}>Sizes and shapes</Text>
        <View style={row}>
          {(["extraSmall", "small", "medium", "large", "extraLarge"] as const).map((size, index) => (
            <Button
              size={size}
              label={["XS", "S", "M", "L", "XL"][index]}
              onPress={() => selected.set(size)}
            />
          ))}
        </View>
        <ThemeProvider
          ref={scope}
          shapes={{ medium: 10 }}
          typography={{ labelLarge: { ...M3.typography("labelLarge"), fontWeight: 600 } }}
          components={{
            button: { shape: "square", size: 48, ripple: ripple() },
            iconButton: { variant: "tonal", size: 44, ripple: ripple() },
            card: { shape: "large" },
          }}
          style={{ gap: 12 }}
        >
          <Card variant="elevated" elevation={3.5} style={{ padding: 16, gap: 12 }}>
            <View style={row}>
              <Text style={M3.typography("titleMedium")}>Local defaults</Text>
              <Button
                label={ripple() ? "Disable ripple" : "Enable ripple"}
                variant="text"
                size="small"
                ripple={false}
                onPress={() => ripple.set(!ripple())}
              />
            </View>
            <View style={row}>
              <Button
                label="Set radius"
                leadingIcon={<ActionIcon name="add" />}
                onPress={() => scope.setTheme({
                  components: { button: { radius: 16, pressedRadius: 4 }, card: { radius: 24, elevation: 6.5 } },
                })}
              />
              <Button
                label="Reset"
                variant="outlined"
                trailingIcon={<ActionIcon name="reset" />}
                onPress={() => scope.setTheme(null)}
              />
              <Button label="Fixed radius" size={44} radius={6} variant="tonal" onPress={() => count.set(count() + 1)} />
              <Button label="Saving" loading />
            </View>
          </Card>
          <Card variant="outlined" style={{ ...row, padding: 16 }}>
            <IconButton accessibilityLabel="Decrease" onPress={() => count.set(count() - 1)}>
              <ActionIcon name="remove" />
            </IconButton>
            <Button label="Reset count" variant="text" onPress={() => count.set(0)}>
              <Text>{() => "Count " + count()}</Text>
            </Button>
            <IconButton accessibilityLabel="Increase" onPress={() => count.set(count() + 1)}>
              <ActionIcon name="add" />
            </IconButton>
          </Card>
        </ThemeProvider>
      </Scroll>
    </View>
  );
}

mount(() => <Window id="main" title="NSH M3 Gallery">{Gallery}</Window>);
