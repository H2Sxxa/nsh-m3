import { signal, View } from "nsh";
import {
  Button, DatePicker, DatePickerDialog, DatePickerPopover, Icon, TimePicker,
  TimePickerDialog, TimePickerPopover, type DatePickerMode,
} from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function DatePickerPage() {
  const date = signal("2026-12-20");
  const dateMode = signal<DatePickerMode>("single");
  const dateDialogOpen = signal(false);

  return (
    <>
      <Section
        title="Dialog & Popover DatePicker"
        code={() =>
          `<DatePickerPopover value="${date()}" trigger={<Button label="${date()}" />} />\n<DatePickerDialog open={${dateDialogOpen()}} value="${date()}" />`
        }
      >
        <View style={{ ...row, gap: 12 }}>
          <DatePickerPopover
            mode={dateMode()}
            value={date()}
            onChange={({ value }) => date.set(value)}
            trigger={
              <Button
                label={`Date Popover: ${date()}`}
                variant="tonal"
                leadingIcon={<Icon source={outlined.CALENDAR_MONTH} size={18} />}
              />
            }
          />
          <Button
            label="Date Dialog"
            variant="outlined"
            onPress={() => dateDialogOpen.set(true)}
          />
        </View>
        <DatePickerDialog
          open={dateDialogOpen()}
          mode={dateMode()}
          value={date()}
          onConfirm={({ value }) => date.set(value)}
          onDismiss={() => dateDialogOpen.set(false)}
        />
      </Section>

      <Section
        title="Docked DatePicker (Single & Range)"
        code={() =>
          `<DatePicker mode="${dateMode()}" value="${date()}" onChange={({ value }) => date.set(value)} />`
        }
      >
        <View style={{ gap: 12 }}>
          <View style={{ ...row, gap: 8 }}>
            <Button
              label="Single"
              size="extraSmall"
              variant={dateMode() === "single" ? "filled" : "outlined"}
              onPress={() => dateMode.set("single")}
            />
            <Button
              label="Range"
              size="extraSmall"
              variant={dateMode() === "range" ? "filled" : "outlined"}
              onPress={() => dateMode.set("range")}
            />
          </View>
          <DatePicker
            mode={dateMode()}
            value={date()}
            onChange={({ value }) => date.set(value)}
          />
        </View>
      </Section>
    </>
  );
}

export function TimePickerPage() {
  const time = signal("09:30");
  const timeDialogOpen = signal(false);

  return (
    <>
      <Section
        title="Dialog & Popover TimePicker"
        code={() =>
          `<TimePickerPopover value="${time()}" trigger={<Button label="${time()}" />} />\n<TimePickerDialog open={${timeDialogOpen()}} value="${time()}" />`
        }
      >
        <View style={{ ...row, gap: 12 }}>
          <TimePickerPopover
            value={time()}
            onChange={({ value }) => time.set(value)}
            trigger={
              <Button
                label={`Time Popover: ${time()}`}
                variant="tonal"
                leadingIcon={<Icon source={outlined.SCHEDULE} size={18} />}
              />
            }
          />
          <Button
            label="Time Dialog"
            variant="outlined"
            onPress={() => timeDialogOpen.set(true)}
          />
        </View>
        <TimePickerDialog
          open={timeDialogOpen()}
          value={time()}
          onConfirm={({ value }) => time.set(value)}
          onDismiss={() => timeDialogOpen.set(false)}
        />
      </Section>

      <Section
        title="Docked TimePicker (built-in Dial / Input toggle)"
        code={() =>
          `<TimePicker value="${time()}" onChange={({ value }) => time.set(value)} />`
        }
      >
        <TimePicker
          value={time()}
          onChange={({ value }) => time.set(value)}
        />
      </Section>
    </>
  );
}
