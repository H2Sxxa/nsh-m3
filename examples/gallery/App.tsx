import {
  colorScheme, computed, mount, reduceMotion, Scroll, signal, Text, token, View,
  windowSize, type JSX, type ViewRef,
} from "nsh";
import { Window } from "nsh/desktop";
import {
  MaterialIcon, type MaterialIconName, AppBar, Card, Drawer, IconButton, M3, Sidebar, SidebarGroup, SidebarItem, ThemeProvider,
  ThemeReveal, ThemeToggleButton, type ColorRole, type ComponentDefaults,
} from "nsh-m3";
import { AppBarPage } from "./pages/AppBar";
import { DrawerPage } from "./pages/Drawer";
import { ButtonPage } from "./pages/Button";
import { CardPage } from "./pages/Card";
import { ColorsPage, galleryTheme } from "./pages/Colors";
import { MotionPage, ShapesPage, TypographyPage } from "./pages/Foundations";
import { IconButtonPage } from "./pages/IconButton";
import { LoadingIndicatorPage } from "./pages/LoadingIndicator";
import { SidebarPage } from "./pages/Sidebar";
import { ThemeProviderPage } from "./pages/ThemeProvider";

interface Page {
  title: string;
  icon: MaterialIconName;
  screen: () => JSX.Element;
}

interface Group {
  title: string;
  icon: MaterialIconName;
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
      icon: "category",
      pages: [
        { title: "Button", icon: "smartButton", screen: ButtonPage },
        { title: "IconButton", icon: "star", screen: IconButtonPage },
        { title: "Card", icon: "creditCard", screen: CardPage },
        { title: "AppBar", icon: "webAsset", screen: AppBarPage },
        { title: "Drawer", icon: "sideNavigation", screen: DrawerPage },
        { title: "Sidebar", icon: "viewSidebar", screen: SidebarPage },
        { title: "Loading indicator", icon: "animation", screen: LoadingIndicatorPage },
        { title: "ThemeProvider", icon: "layers", screen: ThemeProviderPage },
      ],
    },
    {
      title: "Foundations",
      icon: "designServices",
      pages: [
        { title: "Colors", icon: "palette", screen: () => <ColorsPage theme={theme} /> },
        { title: "Typography", icon: "title", screen: TypographyPage },
        { title: "Shapes", icon: "roundedCorner", screen: ShapesPage },
        { title: "Motion", icon: "animation", screen: MotionPage },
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
      const spring = M3.motion(pinned() ? "fastSpatial" : "defaultSpatial");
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
            <MaterialIcon name="close" />
          </IconButton>
        ) : null}
      >
        {groups.map((group) => (
          <SidebarGroup label={group.title} icon={<MaterialIcon name={group.icon} />} defaultExpanded>
            {group.pages.map((page) => (
              <SidebarItem
                label={page.title}
                icon={<MaterialIcon name={page.icon} />}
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
    <ThemeReveal>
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
              <MaterialIcon name={navigationVisible() ? "leftPanelClose" : "menu"} />
            </IconButton>
          }
        >
          <ThemeToggleButton />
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
                    <Text style={{ ...M3.typography(wide() ? "displayMedium" : "headlineMedium"), fontWeight: 600 }}>
                      {current().title}
                    </Text>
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
    </ThemeReveal>
  );
}

mount(() => <Window id="main" title="NSH M3 Gallery">{Gallery}</Window>);
