import { Text, View } from "nsh";
import { Button, ContainedLoadingIndicator, LoadingIndicator } from "nsh-m3";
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
