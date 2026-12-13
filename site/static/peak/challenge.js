import { modelExports } from "../simulation.js";

const controls = document.getElementById("peak-controls");
const example = document.getElementById("peak-example");
const DE = document.documentElement.lang === "de";
const formatter = new Intl.NumberFormat(DE ? "de-DE" : "en-GB");
const TEXT = DE ? {
  window: (elapsed, waiting, battery) => elapsed + " min vergangen · " + waiting + " min Warten · " + battery + " min Speicher",
  over: kw => kw + " über dem Ziel", met: "Ziel erreicht",
  equation: (kw, min, kwh) => kw + " für " + min + " Minuten liefern " + kwh + ".",
  hide: "Zählerabschluss ausblenden", reveal: "Zählerabschluss zeigen",
  meter: (kwh, kw) => "Ohne Speicher hat der Zähler in 15 Minuten " + kwh + " gemessen, im Mittel " + kw + ". Jede vermiedene kWh senkt den Viertelstundenmittelwert um 4 kW.",
} : {
  window: (elapsed, waiting, battery) => elapsed + " min elapsed · " + waiting + " min waiting · " + battery + " min on battery",
  over: kw => kw + " over target", met: "Target met",
  equation: (kw, min, kwh) => kw + " for " + min + " minutes delivers " + kwh + ".",
  hide: "Hide the meter close", reveal: "Reveal the meter close",
  meter: (kwh, kw) => "With the battery idle, the original meter recorded " + kwh + " over 15 minutes, an average of " + kw + ". Over 15 minutes, each 1 kWh of avoided import lowers the mean by 4 kW.",
};
const format = value => formatter.format(value);

async function start() {
  const model = await modelExports;
  const buttons = [...controls.querySelectorAll("[data-choice]")];
  const reveal = document.getElementById("peak-reveal");
  const disclosure = reveal.querySelector("button");
  const meter = document.getElementById("peak-meter");

  // Read both supported choices before replacing the static example.
  const outcomes = buttons.map(button => {
    const choice = Number(button.dataset.choice);
    return {
      minutes: model.minutes_left(choice),
      power: model.battery_kw(),
      energy: model.delivered_kwh(choice),
      mean: model.projected_mean_kw(choice),
      excess: model.excess_kw(choice),
    };
  });
  const target = model.target_kw();
  const closedEnergy = model.closed_kwh();
  const closedMean = model.closed_mean_kw();
  const values = [target, closedEnergy, closedMean, ...outcomes.flatMap(Object.values)];
  if (!values.every(value => Number.isFinite(value) && value >= 0) ||
      outcomes.some(({ minutes }) => !Number.isInteger(minutes) || minutes < 1 || minutes > 5)) {
    throw new Error("Peak model returned an invalid reading");
  }
  document.getElementById("peak-target").textContent = format(target) + " kW";
  document.getElementById("peak-capacity").textContent = format(outcomes[0].power) + " kW";
  function select(index) {
    const button = buttons[index];
    const result = outcomes[index];
    for (const option of buttons) option.setAttribute("aria-pressed", String(button === option));
    const waiting = outcomes[0].minutes - result.minutes;
    for (const mark of controls.querySelectorAll("[data-elapsed]")) {
      const remaining = 15 - Number(mark.dataset.elapsed);
      mark.classList.toggle("supplying", remaining <= result.minutes);
      mark.classList.toggle("waiting", remaining > result.minutes && remaining <= outcomes[0].minutes);
    }
    document.getElementById("peak-window").textContent =
      TEXT.window(15 - outcomes[0].minutes, waiting, result.minutes);
    document.getElementById("peak-mean").textContent = format(result.mean) + " kW";
    const verdict = document.getElementById("peak-verdict");
    verdict.textContent = result.excess > 0 ? TEXT.over(format(result.excess) + " kW") : TEXT.met;
    verdict.className = result.excess > 0 ? "peak-over" : "peak-met";
    document.getElementById("peak-equation").textContent =
      TEXT.equation(format(result.power) + " kW", result.minutes, format(result.energy) + " kWh");
    reveal.hidden = false;
  }
  buttons.forEach((button, index) => button.addEventListener("click", () => select(index)));
  select(0);
  disclosure.addEventListener("click", () => {
    const opening = meter.hidden;
    disclosure.setAttribute("aria-expanded", String(opening));
    disclosure.textContent = opening ? TEXT.hide : TEXT.reveal;
    meter.textContent = opening ? TEXT.meter(format(closedEnergy) + " kWh", format(closedMean) + " kW") : "";
    meter.hidden = !opening;
  });
  // A visitor may have opened the worked example during a slow download.
  if (!example.open) example.hidden = true;
  controls.hidden = false;
}

start().catch(() => {
  example.open = true;
  document.getElementById("peak-unavailable").hidden = false;
});
