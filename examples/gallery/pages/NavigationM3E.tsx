import { signal, Text, View } from "nsh";
import {
  Button, Icon, IconButton, List, ListItem, M3, NavigationBar, NavigationBarItem,
  NavigationRail, NavigationRailItem, SearchBar, SearchView, Tab, Tabs,
} from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function NavigationM3EPage() {
  const tab = signal(0);
  const nav = signal(0);
  const railExpanded = signal(false);
  const query = signal("");
  const searchOpen = signal(false);

  return (
    <>
      <Section
        title="Tabs (Primary & Secondary)"
        code={() =>
          `<Tabs variant="primary">\n  <Tab label="Overview" selected={${tab() === 0}} />\n  <Tab label="Specs" selected={${tab() === 1}} />\n  <Tab label="Motion" selected={${tab() === 2}} />\n</Tabs>`
        }
      >
        <View style={{ gap: 16 }}>
          <Tabs variant="primary">
            <Tab label="Overview" icon={<Icon source={outlined.HOME} size={20} />} selected={tab() === 0} onPress={() => tab.set(0)} />
            <Tab label="Specs" icon={<Icon source={outlined.TUNE} size={20} />} selected={tab() === 1} onPress={() => tab.set(1)} />
            <Tab label="Motion" icon={<Icon source={outlined.ANIMATION} size={20} />} selected={tab() === 2} onPress={() => tab.set(2)} />
          </Tabs>
          <Tabs variant="secondary">
            <Tab label="All" selected={tab() === 0} onPress={() => tab.set(0)} />
            <Tab label="Active" selected={tab() === 1} onPress={() => tab.set(1)} />
            <Tab label="Archived" selected={tab() === 2} onPress={() => tab.set(2)} />
          </Tabs>
        </View>
      </Section>

      <Section
        title="NavigationBar (Vertical & M3E Horizontal)"
        code={`<NavigationBar layout="horizontal">\n  <NavigationBarItem label="Home" selected />\n  <NavigationBarItem label="Inbox" badgeCount={4} />\n</NavigationBar>`}
      >
        <View style={{ gap: 16 }}>
          <NavigationBar layout="vertical">
            <NavigationBarItem label="Home" icon={<Icon source={outlined.HOME} size={22} />} selected={nav() === 0} onPress={() => nav.set(0)} />
            <NavigationBarItem label="Inbox" icon={<Icon source={outlined.MAIL} size={22} />} badgeCount={4} selected={nav() === 1} onPress={() => nav.set(1)} />
            <NavigationBarItem label="Library" icon={<Icon source={outlined.BOOKMARKS} size={22} />} badgeDot selected={nav() === 2} onPress={() => nav.set(2)} />
          </NavigationBar>
          <NavigationBar layout="horizontal">
            <NavigationBarItem label="Home" icon={<Icon source={outlined.HOME} size={22} />} selected={nav() === 0} onPress={() => nav.set(0)} />
            <NavigationBarItem label="Inbox" icon={<Icon source={outlined.MAIL} size={22} />} badgeCount={4} selected={nav() === 1} onPress={() => nav.set(1)} />
            <NavigationBarItem label="Library" icon={<Icon source={outlined.BOOKMARKS} size={22} />} selected={nav() === 2} onPress={() => nav.set(2)} />
          </NavigationBar>
        </View>
      </Section>

      <Section
        title="NavigationRail (Collapsed & Expanded)"
        code={() => `<NavigationRail expanded={${railExpanded()}}>...</NavigationRail>`}
      >
        <View style={{ ...row, alignItems: "stretch", gap: 16 }}>
          <NavigationRail
            expanded={railExpanded()}
            header={
              <IconButton accessibilityLabel="Toggle rail" onPress={() => railExpanded.set(!railExpanded())}>
                <Icon source={railExpanded() ? outlined.MENU_OPEN : outlined.MENU} size={22} />
              </IconButton>
            }
          >
            <NavigationRailItem label="Home" icon={<Icon source={outlined.HOME} size={22} />} selected={nav() === 0} onPress={() => nav.set(0)} />
            <NavigationRailItem label="Inbox" icon={<Icon source={outlined.MAIL} size={22} />} selected={nav() === 1} onPress={() => nav.set(1)} />
            <NavigationRailItem label="Settings" icon={<Icon source={outlined.SETTINGS} size={22} />} selected={nav() === 2} onPress={() => nav.set(2)} />
          </NavigationRail>
          <View style={{ flex: 1, justifyContent: "center" }}>
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodyMedium")}>
              Click the top menu icon to animate between collapsed 80dp and expanded 240dp M3E NavigationRail.
            </Text>
          </View>
        </View>
      </Section>

      <Section
        title="SearchBar & SearchView"
        code={() => `<SearchBar value="${query()}" placeholder="Search components" />\n<SearchBar size="compact" value="${query()}" placeholder="Compact sidebar search" />`}
      >
        <View style={{ gap: 12, maxWidth: 480 }}>
          <SearchBar
            value={query()}
            placeholder="Search Material 3 components"
            onChange={({ value }) => query.set(value)}
          />
          <SearchBar
            size="compact"
            value={query()}
            placeholder="Compact sidebar search (36dp)"
            onChange={({ value }) => query.set(value)}
          />
          <Button label="Open SearchView overlay" variant="tonal" onPress={() => searchOpen.set(true)} />
        </View>
        <SearchView
          open={searchOpen()}
          value={query()}
          placeholder="Search anything..."
          onChange={({ value }) => query.set(value)}
          onDismiss={() => searchOpen.set(false)}
        >
          <List>
            <ListItem headline="ButtonGroup" supportingText="M3E connected action groups" onPress={() => searchOpen.set(false)} />
            <ListItem headline="SplitButton" supportingText="Primary action with trailing menu" onPress={() => searchOpen.set(false)} />
            <ListItem headline="DatePicker" supportingText="Single date and range selection" onPress={() => searchOpen.set(false)} />
          </List>
        </SearchView>
      </Section>
    </>
  );
}
