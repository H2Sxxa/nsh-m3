import { signal, View } from "nsh";
import { Checkbox, RadioButton, RadioGroup, Switch } from "nsh-m3";
import { row, Section } from "../shared";

export function SelectionControlsPage() {
  const wifi = signal(true);
  const bluetooth = signal(false);
  const checkA = signal(true);
  const checkB = signal(false);
  const checkErr = signal(false);
  const plan = signal("pro");

  const allChecked = () => checkA() && checkB();
  const someChecked = () => (checkA() || checkB()) && !allChecked();

  return (
    <>
      <Section
        title="Switch"
        code={() =>
          `<Switch checked={${wifi()}} icons label="Wi-Fi" onChange={({ checked }) => wifi.set(checked)} />\n<Switch checked={${bluetooth()}} label="Bluetooth" onChange={({ checked }) => bluetooth.set(checked)} />`
        }
      >
        <View style={{ ...row, gap: 24 }}>
          <Switch checked={wifi()} icons label="Wi-Fi" onChange={({ checked }) => wifi.set(checked)} />
          <Switch checked={bluetooth()} label="Bluetooth" onChange={({ checked }) => bluetooth.set(checked)} />
          <Switch checked={true} disabled label="Disabled" />
        </View>
      </Section>

      <Section
        title="Checkbox (checked, indeterminate, error)"
        code={() =>
          `<Checkbox checked={${allChecked()}} indeterminate={${someChecked()}} label="Select all" />\n<Checkbox checked={${checkErr()}} error label="Accept terms (required)" />`
        }
      >
        <View style={{ gap: 6 }}>
          <Checkbox
            checked={allChecked()}
            indeterminate={someChecked()}
            label="Select all notifications"
            onChange={({ checked }) => {
              checkA.set(checked);
              checkB.set(checked);
            }}
          />
          <View style={{ paddingLeft: 24, gap: 4 }}>
            <Checkbox checked={checkA()} label="Email updates" onChange={({ checked }) => checkA.set(checked)} />
            <Checkbox checked={checkB()} label="Push alerts" onChange={({ checked }) => checkB.set(checked)} />
          </View>
          <Checkbox
            checked={checkErr()}
            error={!checkErr()}
            label="Required agreement"
            onChange={({ checked }) => checkErr.set(checked)}
          />
        </View>
      </Section>

      <Section
        title="RadioButton & RadioGroup"
        code={() =>
          `<RadioGroup accessibilityLabel="Plan">\n  <RadioButton checked={plan === "starter"} label="Starter" />\n  <RadioButton checked={plan === "pro"} label="Pro" />\n  <RadioButton checked={plan === "enterprise"} label="Enterprise" />\n</RadioGroup>`
        }
      >
        <RadioGroup accessibilityLabel="Plan">
          <RadioButton checked={plan() === "starter"} label="Starter (Free)" onChange={() => plan.set("starter")} />
          <RadioButton checked={plan() === "pro"} label="Pro ($12/mo)" onChange={() => plan.set("pro")} />
          <RadioButton checked={plan() === "enterprise"} label="Enterprise" onChange={() => plan.set("enterprise")} />
        </RadioGroup>
      </Section>
    </>
  );
}
