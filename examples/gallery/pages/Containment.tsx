import { signal, View } from "nsh";
import {
  Button, Carousel, CarouselItem, Divider, Icon, List, ListItem,
  type CarouselOrientation, type CarouselVariant,
} from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function ListPage() {
  const selectedItem = signal(0);

  return (
    <Section
      title="List (M3E Segmented & Standard) + Divider"
      code={`<List variant="segmented">\n  <ListItem headline="Material You" supportingText="Dynamic color system" />\n</List>\n<Divider inset="middleInset" />`}
    >
      <View style={{ gap: 16 }}>
        <View class="bg-m3-surface-container rounded-[20px] p-3">
          <List variant="segmented">
            <ListItem
              overline="DESIGN SYSTEM"
              headline="Material 3 Expressive"
              supportingText="Spring physics, 35 morphing shapes, and vibrant tokens"
              leading={<Icon source={outlined.PALETTE} size={22} />}
              selected={selectedItem() === 0}
              onPress={() => selectedItem.set(0)}
            />
            <ListItem
              headline="Native Shell"
              supportingText="Cross-platform native Rust & TSX UI framework"
              leading={<Icon source={outlined.BOLT} size={22} />}
              selected={selectedItem() === 1}
              onPress={() => selectedItem.set(1)}
            />
            <ListItem
              headline="Accessibility"
              supportingText="Built-in keyboard roving focus and screen-reader roles"
              leading={<Icon source={outlined.ACCESSIBILITY_NEW} size={22} />}
              selected={selectedItem() === 2}
              onPress={() => selectedItem.set(2)}
            />
          </List>
        </View>
        <Divider inset="middleInset" />
      </View>
    </Section>
  );
}

export function CarouselPage() {
  const carouselVariant = signal<CarouselVariant>("multiBrowse");
  const carouselOrientation = signal<CarouselOrientation>("horizontal");
  const variants: CarouselVariant[] = ["multiBrowse", "hero", "centerAlignedHero", "uncontained", "fullScreen"];
  const orientations: CarouselOrientation[] = ["horizontal", "vertical"];

  return (
    <Section
      title="Carousel (drag or click any peek card)"
      code={() =>
        `<Carousel variant="${carouselVariant()}" orientation="${carouselOrientation()}" itemHeight={${carouselOrientation() === "vertical" ? 360 : 210}}>\n  <CarouselItem title="Aurora" subtitle="Primary container" containerColor="primaryContainer" />\n  <CarouselItem title="Meadow" subtitle="Secondary container" containerColor="secondaryContainer" />\n  <CarouselItem title="Solstice" subtitle="Tertiary container" containerColor="tertiaryContainer" />\n</Carousel>`
      }
    >
      <View style={{ gap: 12 }}>
        <View style={{ ...row, gap: 8 }}>
          {variants.map((v) => (
            <Button
              label={v}
              size="extraSmall"
              variant={carouselVariant() === v ? "filled" : "outlined"}
              onPress={() => carouselVariant.set(v)}
            />
          ))}
        </View>
        <View style={{ ...row, gap: 8 }}>
          {orientations.map((o) => (
            <Button
              label={o}
              size="extraSmall"
              variant={carouselOrientation() === o ? "tonal" : "outlined"}
              onPress={() => carouselOrientation.set(o)}
            />
          ))}
        </View>
        {() => {
          const orient = carouselOrientation();
          return (
            <Carousel
              variant={carouselVariant()}
              orientation={orient}
              itemHeight={orient === "vertical" ? 360 : 210}
            >
              <CarouselItem title="Aurora" subtitle="Primary container" containerColor="primaryContainer" />
              <CarouselItem title="Meadow" subtitle="Secondary container" containerColor="secondaryContainer" />
              <CarouselItem title="Solstice" subtitle="Tertiary container" containerColor="tertiaryContainer" />
              <CarouselItem title="Horizon" subtitle="Surface container high" containerColor="surfaceContainerHigh" />
              <CarouselItem title="Dusk" subtitle="Primary fixed dim" containerColor="primaryFixedDim" />
              <CarouselItem title="Canopy" subtitle="Secondary fixed dim" containerColor="secondaryFixedDim" />
              <CarouselItem title="Ember" subtitle="Tertiary fixed dim" containerColor="tertiaryFixedDim" />
              <CarouselItem title="Mist" subtitle="Surface container highest" containerColor="surfaceContainerHighest" />
            </Carousel>
          );
        }}
      </View>
    </Section>
  );
}
