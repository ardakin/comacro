export const PART_IDS = [
  "btn-south", "btn-east", "btn-west", "btn-north",
  "btn-lb", "btn-rb", "btn-back", "btn-start", "btn-guide",
  "trig-l", "trig-r", "stick-l", "stick-r",
  "dpad-up", "dpad-down", "dpad-left", "dpad-right",
] as const;

export type PartId = (typeof PART_IDS)[number];
