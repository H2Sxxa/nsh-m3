import { signal, Text, View } from "nsh";
import {
  Button, ContainedLoadingIndicator, Icon, List, ListItem, LoadingIndicator, M3, RefreshIndicator,
} from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function LoadingIndicatorPage() {
  return (
    <>
      <Section
        title="Configurations"
        code={`<LoadingIndicator />\n<ContainedLoadingIndicator />`}
      >
        <View style={row}>
          <View style={{ alignItems: "center", gap: 8 }}>
            <LoadingIndicator />
            <Text class="text-m3-on-surface-variant">Uncontained</Text>
          </View>
          <View style={{ alignItems: "center", gap: 8 }}>
            <ContainedLoadingIndicator />
            <Text class="text-m3-on-surface-variant">Contained</Text>
          </View>
        </View>
      </Section>
      <Section
        title="Shape sequences"
        code={`<LoadingIndicator shapes={["softBurst", "pentagon", "oval"]} />\n<LoadingIndicator size={24} shapes={["pill", "sunny", "cookie4Sided"]} />`}
      >
        <View style={{ ...row, alignItems: "flex-start" }}>
          <View style={{ alignItems: "center", gap: 8 }}>
            <LoadingIndicator shapes={["softBurst", "pentagon", "oval"]} />
            <Text class="text-m3-on-surface-variant">Custom sequence</Text>
          </View>
          <View style={{ alignItems: "center", gap: 8 }}>
            <LoadingIndicator size={24} shapes={["pill", "sunny", "cookie4Sided"]} />
            <Text class="text-m3-on-surface-variant">Small</Text>
          </View>
        </View>
      </Section>
      <Section
        title="Inside an action"
        code={`<Button\n  label="Saving"\n  variant="tonal"\n  disabled\n  leadingIcon={<LoadingIndicator size={18} shapes={["softBurst", "pill", "oval"]} />}\n/>`}
      >
        <Button
          label="Saving"
          variant="tonal"
          disabled
          leadingIcon={<LoadingIndicator size={18} shapes={["softBurst", "pill", "oval"]} />}
        />
      </Section>
    </>
  );
}

export function RefreshIndicatorPage() {
  const refreshing = signal(false);
  const refreshCount = signal(0);
  const items = signal([
    { title: "Material 3 Expressive", desc: "Pull down on this list to trigger refresh" },
    { title: "Spring Motion Physics", desc: "FastSpatial & DefaultSpatial spring tokens" },
    { title: "35 Morphing Shapes", desc: "AndroidX MaterialShape polygon library" },
    { title: "ContainedLoadingIndicator", desc: "Powers the M3E refresh indicator pill" },
  ]);

  function triggerRefresh() {
    if (refreshing()) return;
    refreshing.set(true);
    setTimeout(() => {
      const next = refreshCount() + 1;
      refreshCount.set(next);
      items.set([
        { title: `Refreshed #${next}`, desc: "New item prepended after M3E pull-to-refresh" },
        ...items().slice(0, 4),
      ]);
      refreshing.set(false);
    }, 1200);
  }

  return (
    <Section
      title="RefreshIndicator (drag down or trigger programmatically)"
      code={() =>
        `<RefreshIndicator refreshing={${refreshing()}} onRefresh={triggerRefresh}>\n  <List variant="segmented">...</List>\n</RefreshIndicator>`
      }
    >
      <View style={{ gap: 12 }}>
        <View style={{ ...row, gap: 12 }}>
          <Button
            label={refreshing() ? "Refreshing..." : "Trigger refresh"}
            variant="tonal"
            leadingIcon={<Icon source={outlined.REFRESH} size={18} />}
            disabled={refreshing()}
            onPress={triggerRefresh}
          />
          <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
            {() => `Completed refreshes: ${refreshCount()}`}
          </Text>
        </View>
        <View
          class="bg-m3-surface-container-low"
          style={{ height: 300, borderRadius: 16, overflow: "hidden" }}
        >
          <RefreshIndicator refreshing={refreshing()} onRefresh={triggerRefresh}>
            <View style={{ padding: 12 }}>
              <List variant="segmented">
                {items().map((item) => (
                  <ListItem
                    headline={item.title}
                    supportingText={item.desc}
                    leading={<Icon source={outlined.AUTO_AWESOME} size={20} />}
                  />
                ))}
              </List>
            </View>
          </RefreshIndicator>
        </View>
      </View>
    </Section>
  );
}
