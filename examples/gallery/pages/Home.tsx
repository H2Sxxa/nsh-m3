import { colorScheme, signal, Text, View } from "nsh";
import {
  Button, Card, Chip, Icon, LoadingIndicator, M3, Shape,
  type ColorRole, type MaterialShape,
} from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import GoogleSansFlex from "../fonts/GoogleSansFlex.woff2";
import { row } from "../shared";

export interface HomePageLink {
  title: string;
  icon: string;
}

export interface HomePageGroup {
  title: string;
  icon: string;
  pages: HomePageLink[];
}

export interface HomePageProps {
  groups: HomePageGroup[];
  compact: () => boolean;
  onNavigate: (title: string) => void;
  onOpenGithub: () => void;
}

const HERO_SHAPES: readonly MaterialShape[] = [
  "softBurst",
  "clover8Leaf",
  "cookie9Sided",
  "flower",
  "heart",
];

const SWATCH_ROLES: readonly { label: string; bg: string; fg: string }[] = [
  { label: "Primary", bg: "bg-m3-primary", fg: "text-m3-on-primary" },
  { label: "Secondary", bg: "bg-m3-secondary", fg: "text-m3-on-secondary" },
  { label: "Tertiary", bg: "bg-m3-tertiary", fg: "text-m3-on-tertiary" },
  { label: "Container", bg: "bg-m3-primary-container", fg: "text-m3-on-primary-container" },
];

export function HomePage(props: HomePageProps) {
  const shapeIndex = signal(0);
  const rounded = signal(true);
  const wideAxis = signal(false);

  const heroShape = () => HERO_SHAPES[shapeIndex()];
  const nextShape = () => shapeIndex.set((shapeIndex() + 1) % HERO_SHAPES.length);
  const surfaceVariant = () => colorScheme() === "light" ? "outlined" : "elevated";
  const heroBg = (): ColorRole => colorScheme() === "light" ? "surfaceContainerLow" : "surfaceContainer";

  const specimenVariations = () =>
    `"ROND" ${rounded() ? 100 : 0}, "wdth" ${wideAxis() ? 115 : 100}, "wght" ${rounded() ? 600 : 500}, "opsz" 32`;

  return (
    <View style={{ gap: 20 }}>
      {/* Hero Banner */}
      <Card
        variant="filled"
        elevation={0}
        shape="extraLargeIncreased"
        containerColor={heroBg()}
        style={{ padding: props.compact() ? 20 : 28, gap: 20 }}
      >
        <View
          style={{
            flexDirection: props.compact() ? "column" : "row",
            alignItems: props.compact() ? "stretch" : "center",
            justifyContent: "space-between",
            gap: 24,
          }}
        >
          <View
            style={{
              flex: props.compact() ? undefined : 1,
              width: props.compact() ? "100%" : undefined,
              minWidth: 0,
              gap: 12,
            }}
          >
            <View style={{ flexDirection: "row", alignItems: "center", gap: 8, maxWidth: "100%" }}>
              <View
                class="bg-m3-secondary-container"
                style={{
                  flexDirection: "row",
                  alignItems: "center",
                  flexShrink: 1,
                  maxWidth: "100%",
                  gap: 6,
                  paddingHorizontal: 12,
                  paddingVertical: 4,
                  borderRadius: 999,
                }}
              >
                <Icon source={outlined.AUTO_AWESOME} size={14} color="onSecondaryContainer" />
                <Text
                  class="text-m3-on-secondary-container"
                  style={{ ...M3.typography("labelMedium"), flexShrink: 1 }}
                >
                  Material 3 Expressive · Google Sans Flex
                </Text>
              </View>
            </View>

            <View style={{ gap: 0 }}>
              <Text
                class="text-m3-on-surface"
                style={{
                  fontFamily: GoogleSansFlex,
                  fontSize: props.compact() ? 40 : 60,
                  lineHeight: props.compact() ? 42 : 62,
                  letterSpacing: props.compact() ? -1.4 : -2.2,
                  fontVariationSettings: '"wght" 560, "wdth" 86, "ROND" 0, "opsz" 72',
                }}
              >
                Material 3,
              </Text>
              <Text
                class="text-m3-primary"
                style={{
                  fontFamily: GoogleSansFlex,
                  fontSize: props.compact() ? 40 : 60,
                  lineHeight: props.compact() ? 44 : 64,
                  letterSpacing: props.compact() ? -1.2 : -1.8,
                  fontVariationSettings: '"wght" 760, "wdth" 108, "ROND" 100, "opsz" 72',
                }}
              >
                expressive.
              </Text>
            </View>

            <Text class="text-m3-on-surface-variant" style={{ ...M3.typography("bodyLarge"), maxWidth: 640 }}>
              Native Rust &amp; TSX design system with dynamic Material You palettes, spring motion physics,
              35 morphing shapes, and variable font typography.
            </Text>

            <View style={{ ...row, gap: 10, paddingTop: 4 }}>
              <Button
                label="Explore Components"
                variant="filled"
                onPress={() => props.onNavigate("Button")}
              />
              <Button
                label="Customize Theme"
                variant="tonal"
                onPress={() => props.onNavigate("Colors")}
              />
              <Button
                label="Typography"
                variant="outlined"
                onPress={() => props.onNavigate("Typography")}
              />
              <Button
                label="GitHub"
                variant="text"
                onPress={props.onOpenGithub}
              />
            </View>
          </View>

          <View
            onPress={nextShape}
            accessibilityLabel={`Morph hero shape, currently ${heroShape()}`}
            style={{
              width: 176,
              flexShrink: 0,
              alignItems: "center",
              justifyContent: "center",
              gap: 8,
              padding: 8,
              alignSelf: props.compact() ? "center" : "auto",
            }}
          >
            <Shape
              shape={heroShape()}
              size={112}
              containerColor="primaryContainer"
              contentColor="onPrimaryContainer"
            >
              <Icon source={outlined.AUTO_AWESOME} size={36} />
            </Shape>
            <Text
              class="text-m3-on-surface-variant"
              style={{ ...M3.typography("labelSmall"), textAlign: "center", numberOfLines: 1 }}
            >
              {() => `Tap to morph · ${heroShape()}`}
            </Text>
          </View>
        </View>
      </Card>

      {/* Live M3E Highlights */}
      <View style={{ flexDirection: "row", flexWrap: "wrap", gap: 16 }}>
        {/* Google Sans Flex Specimen */}
        <Card
          variant={surfaceVariant()}
          elevation={0}
          shape="extraLarge"
          style={{
            flexGrow: 1,
            flexBasis: props.compact() ? "100%" : 280,
            minWidth: 0,
            maxWidth: "100%",
            padding: 20,
            gap: 14,
            justifyContent: "space-between",
          }}
        >
          <View style={{ gap: 10 }}>
            <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between" }}>
              <Text style={M3.typography("titleMediumEmphasized")}>Google Sans Flex</Text>
              <Icon source={outlined.TITLE} size={20} color="primary" />
            </View>
            <View class="bg-m3-surface-container-low transition-colors" style={{ padding: 14, borderRadius: 14, gap: 4 }}>
              <Text
                style={{
                  ...M3.typography("headlineSmallEmphasized"),
                  fontFamily: GoogleSansFlex,
                  fontVariationSettings: specimenVariations(),
                }}
              >
                Aa Expressive
              </Text>
              <Text class="text-m3-on-surface-variant" style={M3.typography("labelSmall")}>
                {() => `ROND ${rounded() ? 100 : 0} · wdth ${wideAxis() ? 115 : 100} · auto opsz`}
              </Text>
            </View>
            <View style={{ ...row, gap: 8 }}>
              <Chip
                variant="filter"
                label="ROND 100"
                selected={rounded()}
                onPress={() => rounded.set(!rounded())}
              />
              <Chip
                variant="filter"
                label="Wide"
                selected={wideAxis()}
                onPress={() => wideAxis.set(!wideAxis())}
              />
            </View>
          </View>
          <View style={{ alignItems: "flex-start" }}>
            <Button size="extraSmall" variant="text" label="Open Typography" onPress={() => props.onNavigate("Typography")} />
          </View>
        </Card>

        {/* Dynamic Material You */}
        <Card
          variant={surfaceVariant()}
          elevation={0}
          shape="extraLarge"
          style={{
            flexGrow: 1,
            flexBasis: props.compact() ? "100%" : 260,
            minWidth: 0,
            maxWidth: "100%",
            padding: 20,
            gap: 14,
            justifyContent: "space-between",
          }}
        >
          <View style={{ gap: 10 }}>
            <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between" }}>
              <Text style={M3.typography("titleMediumEmphasized")}>Dynamic Color</Text>
              <Icon source={outlined.PALETTE} size={20} color="primary" />
            </View>
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
              Seed-generated palettes, contrast tuning, and scoped ThemeProvider overrides.
            </Text>
            <View style={{ flexDirection: "row", gap: 8 }}>
              {SWATCH_ROLES.map((swatch) => (
                <View
                  class={swatch.bg}
                  style={{
                    flex: 1,
                    height: 44,
                    borderRadius: 12,
                    alignItems: "center",
                    justifyContent: "center",
                  }}
                >
                  <Text class={swatch.fg} style={M3.typography("labelSmall")}>
                    {swatch.label.slice(0, 3)}
                  </Text>
                </View>
              ))}
            </View>
          </View>
          <View style={{ alignItems: "flex-start" }}>
            <Button size="extraSmall" variant="text" label="Open Colors" onPress={() => props.onNavigate("Colors")} />
          </View>
        </Card>

        {/* Motion & Shapes */}
        <Card
          variant={surfaceVariant()}
          elevation={0}
          shape="extraLarge"
          style={{
            flexGrow: 1,
            flexBasis: props.compact() ? "100%" : 260,
            minWidth: 0,
            maxWidth: "100%",
            padding: 20,
            gap: 14,
            justifyContent: "space-between",
          }}
        >
          <View style={{ gap: 10 }}>
            <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between" }}>
              <Text style={M3.typography("titleMediumEmphasized")}>Shapes &amp; Motion</Text>
              <Icon source={outlined.ANIMATION} size={20} color="primary" />
            </View>
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
              35 AndroidX MaterialShape geometries paired with M3E spatial &amp; effects springs.
            </Text>
            <View style={{ flexDirection: "row", alignItems: "center", gap: 14, paddingVertical: 2 }}>
              <LoadingIndicator size={40} />
              <Shape shape="clover8Leaf" size={40} containerColor="tertiaryContainer" contentColor="onTertiaryContainer" />
              <Shape shape="cookie9Sided" size={40} containerColor="secondaryContainer" contentColor="onSecondaryContainer" />
            </View>
          </View>
          <View style={{ ...row, gap: 4 }}>
            <Button size="extraSmall" variant="text" label="Shapes" onPress={() => props.onNavigate("Shapes")} />
            <Button size="extraSmall" variant="text" label="Motion" onPress={() => props.onNavigate("Motion")} />
          </View>
        </Card>
      </View>

      {/* Category Directory */}
      <View style={{ gap: 12 }}>
        <View style={{ gap: 2 }}>
          <Text
            style={{
              ...M3.typography("headlineSmallEmphasized"),
              fontFamily: GoogleSansFlex,
              fontVariationSettings: '"ROND" 100, "opsz" 24',
            }}
          >
            Component Catalog
          </Text>
          <Text class="text-m3-on-surface-variant" style={M3.typography("bodyMedium")}>
            Jump directly to any component or foundation showcase.
          </Text>
        </View>

        <View style={{ flexDirection: "row", flexWrap: "wrap", gap: 16 }}>
          {props.groups.map((group) => (
            <Card
              variant={surfaceVariant()}
              elevation={0}
              shape="extraLarge"
              style={{
                flexGrow: 1,
                flexBasis: props.compact() ? "100%" : 290,
                minWidth: 0,
                maxWidth: "100%",
                padding: 18,
                gap: 12,
              }}
            >
              <View style={{ flexDirection: "row", alignItems: "center", gap: 12 }}>
                <View
                  class="bg-m3-secondary-container"
                  style={{
                    width: 40,
                    height: 40,
                    borderRadius: 14,
                    alignItems: "center",
                    justifyContent: "center",
                  }}
                >
                  <Icon source={group.icon} size={20} color="onSecondaryContainer" />
                </View>
                <View style={{ flex: 1, minWidth: 0 }}>
                  <Text style={M3.typography("titleMediumEmphasized")}>{group.title}</Text>
                  <Text class="text-m3-on-surface-variant" style={M3.typography("labelSmall")}>
                    {`${group.pages.length} showcases`}
                  </Text>
                </View>
              </View>

              <View style={{ ...row, gap: 8 }}>
                {group.pages.map((page) => (
                  <Chip
                    variant="assist"
                    label={page.title}
                    onPress={() => props.onNavigate(page.title)}
                  />
                ))}
              </View>
            </Card>
          ))}
        </View>
      </View>
    </View>
  );
}
