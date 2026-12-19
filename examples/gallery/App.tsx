import {
  colorScheme, computed, Image, mount, reduceMotion, Scroll, setColorScheme, signal, Text, token,
  View, windowSize, type JSX, type ViewRef,
} from "nsh";
import { Window } from "nsh/desktop";
import {
  AppBar, Card, Drawer, IconButton, M3, Sidebar, SidebarGroup, SidebarItem, ThemeProvider,
  type ColorRole, type ComponentDefaults,
} from "nsh-m3";
import { AppBarPage } from "./pages/AppBar";
import { DrawerPage } from "./pages/Drawer";
import { ButtonPage } from "./pages/Button";
import { CardPage } from "./pages/Card";
import { ColorsPage, galleryTheme } from "./pages/Colors";
import { MotionPage, ShapesPage, TypographyPage } from "./pages/Foundations";
import { IconButtonPage } from "./pages/IconButton";
import { SidebarPage } from "./pages/Sidebar";
import { ThemeProviderPage } from "./pages/ThemeProvider";
import { icon, type IconName } from "./shared";

interface Page {
  title: string;
  icon: IconName;
  screen: () => JSX.Element;
}

interface Group {
  title: string;
  icon: IconName;
  pages: Page[];
}

function Gallery() {
  const theme = galleryTheme();
  const compact = computed(() => windowSize().width < 680);
  const wide = computed(() => windowSize().width >= 1100);
  const sidebarWidth = () => wide() ? 288 : 248;
  const inset = () => compact() ? 8 : 16;
  const groups: Group[] = [
    {
      title: "Components",
      icon: "components",
      pages: [
        { title: "Button", icon: "button", screen: ButtonPage },
        { title: "IconButton", icon: "icon", screen: IconButtonPage },
        { title: "Card", icon: "card", screen: CardPage },
        { title: "AppBar", icon: "appbar", screen: AppBarPage },
        { title: "Drawer", icon: "drawer", screen: DrawerPage },
        { title: "Sidebar", icon: "sidebar", screen: SidebarPage },
        { title: "ThemeProvider", icon: "layers", screen: ThemeProviderPage },
      ],
    },
    {
      title: "Foundations",
      icon: "foundations",
      pages: [
        { title: "Colors", icon: "palette", screen: () => <ColorsPage theme={theme} /> },
        { title: "Typography", icon: "type", screen: TypographyPage },
        { title: "Shapes", icon: "shape", screen: ShapesPage },
        { title: "Motion", icon: "motion", screen: MotionPage },
      ],
    },
  ];
  const current = signal(groups[0].pages[0]);
  const menu = signal(false);
  const pinned = signal(true);
  const navigationVisible = () => compact() ? menu() : pinned();
  let body!: ViewRef;
  function toggleNavigation() {
    if (!compact() && !reduceMotion()) {
      const spring = M3.motion(pinned() ? "fastEffects" : "defaultSpatial");
      body.animateLayout({ type: "spring", ...spring });
    }
    const visible = compact() ? menu : pinned;
    visible.set(!visible());
  }
  const dark = () => colorScheme() === "dark";
  const navigationTheme = computed((): ComponentDefaults => {
    const containerColor: ColorRole = dark() ? "surfaceContainerLow" : "surfaceContainer";
    return {
      appBar: { containerColor },
      sidebar: { containerColor, expandedOpacity: dark() ? 0 : 0.10 },
      drawer: { containerColor },
    };
  });
  function select(page: Page) {
    current.set(page);
    menu.set(false);
  }

  function Navigation() {
    return (
      <Sidebar
        testID="gallery-sidebar"
        style={{ width: compact() ? "100%" : sidebarWidth(), height: "100%" }}
        header={compact() ? (
          <IconButton accessibilityLabel="Close navigation" onPress={() => menu.set(false)}>
            <Image {...icon("close")} />
          </IconButton>
        ) : null}
      >
        {groups.map((group) => (
          <SidebarGroup label={group.title} icon={<Image {...icon(group.icon)} />} defaultExpanded>
            {group.pages.map((page) => (
              <SidebarItem
                label={page.title}
                icon={<Image {...icon(page.icon)} />}
                selected={current() === page}
                onPress={() => select(page)}
              />
            ))}
          </SidebarGroup>
        ))}
      </Sidebar>
    );
  }

  return (
    <ThemeProvider
      components={navigationTheme()}
      class="flex-1 flex-col text-m3-on-surface"
      style={{ backgroundColor: token(dark() ? "m3-surface-container-low" : "m3-surface-container") }}
    >
      <AppBar
        testID="gallery-appbar"
        title="NSH M3"
        navigation={
          <IconButton
            accessibilityLabel={navigationVisible() ? "Hide navigation" : "Open navigation"}
            onPress={toggleNavigation}
          >
            <Image {...icon(navigationVisible() ? "collapse" : "menu")} />
          </IconButton>
        }
      >
        <IconButton
          accessibilityLabel={dark() ? "Light theme" : "Dark theme"}
          onPress={() => setColorScheme(dark() ? "light" : "dark")}
        >
          <Image {...icon(dark() ? "sun" : "moon")} />
        </IconButton>
      </AppBar>
      <View ref={body} class="flex-1 flex-row" style={{ minHeight: 0, overflow: "hidden" }}>
        <If when={!compact()}>
          <View
            style={{ marginLeft: pinned() ? 0 : -sidebarWidth(), pointerEvents: pinned() ? "auto" : "none" }}
            accessibilityElementsHidden={!pinned()}
          >
            <Navigation />
          </View>
        </If>
        <Card
          testID="gallery-panel"
          shape={compact() ? "extraLarge" : "extraLargeIncreased"}
          elevation={0}
          style={{
            flex: 1, minWidth: 0, overflow: "hidden",
            marginLeft: compact() || !pinned() ? inset() : 0,
            marginRight: inset(), marginBottom: inset(),
            backgroundColor: token("m3-surface-container-lowest"),
          }}
        >
          {(() => {
            const Screen = current().screen;
            return (
              <Scroll
                style={{ flex: 1 }}
                contentStyle={{ alignItems: "center", padding: compact() ? 16 : wide() ? 40 : 24 }}
              >
                <View style={{ width: "100%", maxWidth: 1000, gap: wide() ? 24 : 16 }}>
                  <View class="flex-row items-center gap-3">
                    <View
                      class="bg-m3-primary-container text-m3-on-primary-container items-center justify-center"
                      style={{ width: 48, height: 48, borderRadius: M3.radius("largeIncreased", 48) }}
                    >
                      <Image {...icon(current().icon, 26)} />
                    </View>
                    <Text style={{ ...M3.typography(wide() ? "displayMedium" : "headlineMedium"), fontWeight: 600, flex: 1 }}>
                      {current().title}
                    </Text>
                  </View>
                  <Screen />
                </View>
              </Scroll>
            );
          })()}
        </Card>
      </View>
      <If when={compact()}>
        <Drawer open={menu()} accessibilityLabel="Navigation" onDismiss={() => menu.set(false)}>
          <Navigation />
        </Drawer>
      </If>
    </ThemeProvider>
  );
}

mount(() => <Window id="main" title="NSH M3 Gallery">{Gallery}</Window>);
