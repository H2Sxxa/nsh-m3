import { signal, Text, View } from "nsh";
import {
  AppBar, Avatar, Button, Icon, IconButton, M3, SearchAppBar, ThemeProvider,
  type ThemeProviderRef,
} from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function AppBarPage() {
  let scope!: ThemeProviderRef;
  const starred = signal(false);
  const collapsed = signal(false);
  const centered = signal(true);
  const searchQuery = signal("");
  return (
    <>
      <Section
        title="SearchAppBar (M3E)"
        code={() =>
          `<SearchAppBar\n  value="${searchQuery()}"\n  placeholder="Search files & settings"\n  navigation={<IconButton accessibilityLabel="Menu"><Icon source={outlined.MENU} /></IconButton>}\n  searchTrailing={<IconButton accessibilityLabel="Voice"><Icon source={outlined.MIC} /></IconButton>}\n>\n  <Avatar name="Material 3" size="small" />\n</SearchAppBar>`
        }
      >
        <View style={{ gap: 10 }}>
          <SearchAppBar
            value={searchQuery()}
            placeholder="Search files & settings"
            onChange={({ value }) => searchQuery.set(value)}
            navigation={
              <IconButton accessibilityLabel="Open menu">
                <Icon source={outlined.MENU} size={22} />
              </IconButton>
            }
            searchTrailing={
              <IconButton accessibilityLabel="Voice search" size="extraSmall">
                <Icon source={outlined.MIC} size={20} />
              </IconButton>
            }
          >
            <Avatar name="Material 3" size="small" />
          </SearchAppBar>
          <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
            {() => (searchQuery() ? `Query: "${searchQuery()}"` : "Type in the SearchAppBar pill above")}
          </Text>
        </View>
      </Section>

      <Section
        title="Flexible Medium / Large AppBar (M3E)"
        code={() =>
          `<AppBar\n  variant="medium"\n  centered={${centered()}}\n  collapsed={${collapsed()}}\n  title="Expressive Library"\n  subtitle="35 shapes · Spring physics"\n/>`
        }
      >
        <View style={{ gap: 12 }}>
          <AppBar
            variant="medium"
            centered={centered()}
            collapsed={collapsed()}
            title="Expressive Library"
            subtitle="35 shapes · Spring physics"
            navigation={
              <IconButton accessibilityLabel="Back">
                <Icon source={outlined.ARROW_BACK} size={22} />
              </IconButton>
            }
          >
            <IconButton accessibilityLabel="More">
              <Icon source={outlined.MORE_VERT} size={22} />
            </IconButton>
          </AppBar>
          <View style={row}>
            <Button
              label={collapsed() ? "Expand" : "Collapse"}
              variant="tonal"
              onPress={() => collapsed.set(!collapsed())}
            />
            <Button
              label={centered() ? "Align start" : "Center title"}
              variant="outlined"
              onPress={() => centered.set(!centered())}
            />
          </View>
        </View>
      </Section>

      <Section
        title="Title and actions"
        code={() =>
          `<AppBar title="${starred() ? "Starred" : "All files"}">\n  <IconButton\n    accessibilityLabel="Toggle starred files"\n    variant="${starred() ? "tonal" : "text"}"\n    onPress={() => starred.set(!starred())}\n  >\n    <Icon source={outlined.STAR} />\n  </IconButton>\n</AppBar>`
        }
      >
        <AppBar title={starred() ? "Starred" : "All files"}>
          <IconButton
            accessibilityLabel="Toggle starred files"
            variant={starred() ? "tonal" : "text"}
            onPress={() => starred.set(!starred())}
          >
            <Icon source={outlined.STAR} />
          </IconButton>
        </AppBar>
      </Section>
      <Section
        title="Scoped color roles"
        code={`<ThemeProvider components={{ appBar: { containerColor: "primaryContainer" } }}>\n  <AppBar title="Theme default" />\n  <AppBar title="Instance override" containerColor="secondaryContainer" />\n</ThemeProvider>`}
      >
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
