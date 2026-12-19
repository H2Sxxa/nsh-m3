import { colorScheme, mount, Scroll, setColorScheme, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, ThemeProvider, type ColorScheme, type ThemeProviderRef } from "nsh-m3";

function swatch(label: string, colors: ColorScheme) {
  return (
    <View style={{ backgroundColor: colors.primaryContainer, padding: 12, borderRadius: 12 }}>
      <Text style={{ color: colors.onPrimaryContainer }}>{label}</Text>
      <Text style={{ color: colors.onPrimaryContainer }}>{colors.primary}</Text>
    </View>
  );
}

function Scopes() {
  let outer!: ThemeProviderRef;
  const override = signal(true);
  const dark = () => colorScheme() === "dark";
  const section = { padding: 12, gap: 8, borderRadius: 16 } as const;
  return (
    <Scroll class="flex-1 bg-m3-surface" contentStyle={{ padding: 16, gap: 12 }}>
      <Button label="Automatic" />
      <Button
        label={dark() ? "Light theme" : "Dark theme"}
        variant="outlined"
        onPress={() => setColorScheme(dark() ? "light" : "dark")}
      />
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
    </Scroll>
  );
}

mount(() => <Window id="main" title="Theme scopes">{Scopes}</Window>);
