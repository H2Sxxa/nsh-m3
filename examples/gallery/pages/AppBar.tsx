import { signal, View } from "nsh";
import { MaterialIcon, AppBar, Button, IconButton, ThemeProvider, type ThemeProviderRef } from "nsh-m3";
import { row, Section } from "../shared";

export function AppBarPage() {
  let scope!: ThemeProviderRef;
  const starred = signal(false);
  return (
    <>
      <Section title="Title and actions">
        <AppBar title={starred() ? "Starred" : "All files"}>
          <IconButton
            accessibilityLabel="Toggle starred files"
            variant={starred() ? "tonal" : "text"}
            onPress={() => starred.set(!starred())}
          >
            <MaterialIcon name="star" />
          </IconButton>
        </AppBar>
      </Section>
      <Section title="Scoped color roles">
        <ThemeProvider ref={scope} components={{ appBar: { containerColor: "primaryContainer" } }}>
          <AppBar testID="scoped-bar" title="Theme default" />
          <AppBar testID="local-bar" title="Instance override" containerColor="secondaryContainer" />
        </ThemeProvider>
        <View style={row}>
          <Button
            label="Use tertiary"
            onPress={() => scope.setTheme({ components: { appBar: { containerColor: "tertiaryContainer" } } })}
          />
          <Button label="Reset" variant="text" onPress={() => scope.setTheme(null)} />
        </View>
      </Section>
    </>
  );
}
