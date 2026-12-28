import { signal, Text, View } from "nsh";
import { Icon, Button, M3 } from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function Variants() {
  const selected = signal("filled");
  return (
    <Section
      title="Variants"
      code={() =>
        `<Button\n  label="${selected()[0].toUpperCase() + selected().slice(1)}"\n  variant="${selected()}"\n  onPress={() => {}}\n/>`
      }
    >
      <View style={row}>
        {(["filled", "elevated", "tonal", "outlined", "text"] as const).map((variant) => (
          <Button
            label={variant[0].toUpperCase() + variant.slice(1)}
            variant={variant}
            onPress={() => selected.set(variant)}
          />
        ))}
      </View>
      <Text class="text-m3-on-surface-variant" style={M3.typography("bodyMedium")}>
        {() => "Selected variant: " + selected()}
      </Text>
    </Section>
  );
}

export function ButtonPage() {
  const ripple = signal(true);
  const sizeLabel = signal("Small · 40");
  const additions = signal(0);
  const toggleFilled = signal(true);
  const toggleTonal = signal(false);
  const toggleOutlined = signal(true);
  const toggleElevated = signal(false);
  const sizes = [
    ["XS", "extraSmall", "Extra small · 32"],
    ["S", "small", "Small · 40"],
    ["M", "medium", "Medium · 56"],
    ["L", "large", "Large · 96"],
    ["XL", "extraLarge", "Extra large · 136"],
  ] as const;
  return (
    <>
      <Variants />
      <Section
        title="Toggle buttons (M3E)"
        code={() =>
          `<Button label="Bookmark" variant="filled" selected={${toggleFilled()}} onPress={() => toggleFilled.set(!toggleFilled())} />\n<Button label="Favorite" variant="tonal" selected={${toggleTonal()}} />\n<Button label="Filter" variant="outlined" selected={${toggleOutlined()}} />\n<Button label="Pin" variant="elevated" selected={${toggleElevated()}} />`
        }
      >
        <View style={row}>
          <Button
            label="Bookmark"
            variant="filled"
            leadingIcon={<Icon source={outlined.BOOKMARK} />}
            selected={toggleFilled()}
            onPress={() => toggleFilled.set(!toggleFilled())}
          />
          <Button
            label="Favorite"
            variant="tonal"
            leadingIcon={<Icon source={outlined.FAVORITE} />}
            selected={toggleTonal()}
            onPress={() => toggleTonal.set(!toggleTonal())}
          />
          <Button
            label="Filter"
            variant="outlined"
            leadingIcon={<Icon source={outlined.TUNE} />}
            selected={toggleOutlined()}
            onPress={() => toggleOutlined.set(!toggleOutlined())}
          />
          <Button
            label="Pin"
            variant="elevated"
            leadingIcon={<Icon source={outlined.STAR} />}
            selected={toggleElevated()}
            onPress={() => toggleElevated.set(!toggleElevated())}
          />
        </View>
      </Section>
      <Section
        title="Icons and states"
        code={() =>
          `<Button\n  label="${additions() ? "Added " + additions() : "Add"}"\n  leadingIcon={<Icon source={outlined.ADD} />}\n  onPress={() => additions.update((n) => n + 1)}\n/>\n<Button label="Disabled" disabled />\n<Button label="Saving" loading />`
        }
      >
        <View style={row}>
          <Button label={additions() ? "Added " + additions() : "Add"} leadingIcon={<Icon source={outlined.ADD} />} onPress={() => additions.update((n) => n + 1)} />
          <Button label="Reset" variant="tonal" trailingIcon={<Icon source={outlined.REFRESH} />} onPress={() => additions.set(0)} />
          <Button label="Disabled" disabled />
          <Button label="Saving" loading />
        </View>
      </Section>
      <Section
        title="Shape and press feedback"
        code={() =>
          `<Button label="Round" shape="round" ripple={${ripple()}} />\n<Button label="Square" shape="square" ripple={${ripple()}} />\n<Button label="16 → 4" size={48} radius={16} pressedRadius={4} ripple={${ripple()}} />`
        }
      >
        <View style={row}>
          <Button label="Round" shape="round" ripple={ripple()} />
          <Button label="Square" shape="square" ripple={ripple()} />
          <Button label="Fixed radius" radius={6} ripple={ripple()} />
          <Button label="16 → 4" size={48} radius={16} pressedRadius={4} ripple={ripple()} />
        </View>
        <View style={row}>
          <Button label={ripple() ? "Disable ripple" : "Enable ripple"} variant="outlined"
            ripple={false} onPress={() => ripple.set(!ripple())} />
        </View>
      </Section>
      <Section
        title="Sizes"
        code={`<Button size="extraSmall" label="XS" />\n<Button size="small" label="S" />\n<Button size="medium" label="M" />\n<Button size="large" label="L" />\n<Button size="extraLarge" label="XL" />`}
      >
        <View style={row}>
          {sizes.map(([label, size, description]) => (
            <Button size={size} label={label} onPress={() => sizeLabel.set(description)} />
          ))}
        </View>
        <Text class="text-m3-on-surface-variant">{sizeLabel()}</Text>
      </Section>
    </>
  );
}
