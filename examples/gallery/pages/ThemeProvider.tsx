import { signal, Text, View } from "nsh";
import { Button, ThemeProvider, type ColorScheme, type ThemeProviderRef } from "nsh-m3";

function swatch(label: string, colors: ColorScheme) {
  return (
    <View style={{ backgroundColor: colors.primaryContainer, padding: 12, borderRadius: 12 }}>
      <Text style={{ color: colors.onPrimaryContainer }}>{label}</Text>
      <Text style={{ color: colors.onPrimaryContainer }}>{colors.primary}</Text>
    </View>
  );
}

export function ThemeProviderPage() {
  let outer!: ThemeProviderRef;
  const override = signal(true);
  const section = { padding: 12, gap: 8, borderRadius: 16 } as const;
  return (
    <View style={{ gap: 12 }}>
      <Button label="Automatic" />
      <ThemeProvider
        style={section}
        ref={outer}
        seed="#008577"
        render={(colors) => swatch("Outer palette", colors)}
      >
        <Button label="Outer" onPress={() => outer.setTheme({ seed: "#d34d48" })} />
        <Button
          label="Override outer primary"
          onPress={() => outer.setTheme({
            colors: {
              primary: { light: "#114488", dark: "#aecbff" },
              onPrimary: { light: "#ffffff", dark: "#09284e" },
            },
          })}
        />
        <Button
          label="Change button corners"
          variant="outlined"
          onPress={() => outer.setTheme({ components: { button: { radius: 16, pressedRadius: 4 } } })}
        />
        <Button label="Reset outer theme" variant="text" onPress={() => outer.setTheme(null)} />
        <ThemeProvider
          style={section}
          theme={{
            cssVars: {
              light: override() ? { "m3-primary": "#61408e" } : {},
              dark: override() ? { "m3-primary": "#d7baff" } : {},
            },
          }}
          render={(colors) => swatch("Inherited container", colors)}
        >
          <Button
            label={override() ? "Inherit primary" : "Override primary"}
            onPress={() => override.set(!override())}
          />
        </ThemeProvider>
        <ThemeProvider style={section} seed="#6750a4">
          <Button label="Inner" />
        </ThemeProvider>
        <Button label="Sibling" />
      </ThemeProvider>
    </View>
  );
}
