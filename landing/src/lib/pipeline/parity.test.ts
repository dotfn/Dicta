import { describe, it } from "node:test";
import assert from "node:assert/strict";

import {
  computeHudAudioLevel,
  downmixToMono,
  evaluateSpeechGate,
  resampleLinear,
} from "./capture.ts";
import {
  prepareSamplesForWhisper,
  sanitizeTranscript,
  SHORT_CLIP_PAD_SAMPLES,
  stripWhisperArtifacts,
} from "./sttSanitize.ts";
import {
  cleanDeterministic,
  normalizeSentenceSpacing,
  polishPunctuation,
  runCleanupPipeline,
  validateAgainstDrift,
} from "../cleanup.ts";
import { computeCursorInsertion, shouldPrependSpace } from "./inject.ts";

describe("capture.rs parity", () => {
  it("downmixes stereo to mono", () => {
    const stereo = [0.2, 0.6, -0.4, 0.4];
    const mono = downmixToMono(stereo, 2);
    assert.equal(mono.length, 2);
    assert.ok(Math.abs(mono[0]! - 0.4) < 1e-6);
    assert.ok(Math.abs(mono[1]! - 0.0) < 1e-6);
  });

  it("resamples 48k to 16k", () => {
    const input = Array.from({ length: 480 }, (_, i) => i / 480);
    const out = resampleLinear(input, 48_000, 16_000);
    assert.equal(out.length, 160);
    assert.ok(Math.abs(out[0]! - 0.0) < 1e-6);
    assert.ok(Math.abs(out[80]! - 0.5) < 0.01);
  });

  it("speech gate rejects short tap (< 250 ms)", () => {
    const speech = new Float32Array(3_200).fill(0.12);
    assert.equal(evaluateSpeechGate(speech, 180), "too_short");
  });

  it("speech gate rejects silence, ambient room noise, and single key-release click", () => {
    // Pure digital silence for 1.5 seconds
    const silence = new Float32Array(24_000);
    assert.equal(evaluateSpeechGate(silence, 1_500), "silence");

    // Typical quiet room mic noise floor (~0.002 amplitude)
    const ambient = new Float32Array(24_000);
    for (let i = 0; i < ambient.length; i++) {
      ambient[i] = i % 2 === 0 ? 0.002 : -0.002;
    }
    assert.equal(evaluateSpeechGate(ambient, 1_500), "silence");

    // Single brief key-release click inside an otherwise silent recording
    const click = new Float32Array(24_000).fill(0.0005);
    for (let i = 22_000; i < 22_006; i++) {
      click[i] = 0.04;
    }
    assert.equal(evaluateSpeechGate(click, 1_500), "silence");
  });

  it("speech gate accepts soft speech even with leading silence", () => {
    // 1.2s silence followed by a 0.3s soft spoken word (~0.028 peak)
    const samples = new Float32Array(24_000).fill(0.0005);
    for (let i = 0; i < 24_000 - 19_200; i++) {
      samples[19_200 + i] = Math.sin(i * 0.12) * 0.028;
    }
    assert.equal(evaluateSpeechGate(samples, 1_500), "proceed");
  });

  it("computes HUD audio level with capture.rs power curve", () => {
    assert.equal(computeHudAudioLevel(0), 0);
    assert.equal(computeHudAudioLevel(0.5), 1);
    const mid = computeHudAudioLevel(0.05);
    assert.ok(mid > 0.4 && mid < 0.46);
  });
});

describe("stt.rs parity", () => {
  it("rejects micro-taps and pads short clips to 1.1s", () => {
    assert.equal(prepareSamplesForWhisper(new Float32Array(2_879)), null);
    const shortClip = new Float32Array(6_400).fill(0.1);
    const padded = prepareSamplesForWhisper(shortClip);
    assert.ok(padded);
    assert.equal(padded.length, SHORT_CLIP_PAD_SAMPLES);
    assert.ok(Math.abs(padded[0]! - 0.1) < 1e-6);
    assert.equal(padded[SHORT_CLIP_PAD_SAMPLES - 1], 0);
  });

  it("filters blank audio and silence hallucinations", () => {
    assert.equal(stripWhisperArtifacts("  [BLANK_AUDIO]  "), "");
    assert.equal(sanitizeTranscript("(silencio)"), "");
    assert.equal(sanitizeTranscript("[Música] [BLANK_AUDIO]"), "");
    assert.equal(sanitizeTranscript("..."), "");
    assert.equal(sanitizeTranscript("   , . ! ?  "), "");
    assert.equal(sanitizeTranscript("Thanks for watching."), "");
    assert.equal(
      sanitizeTranscript("Subtítulos realizados por la comunidad de Amara.org"),
      "",
    );
    assert.equal(stripWhisperArtifacts("Hola mundo"), "Hola mundo");
    assert.equal(sanitizeTranscript("Gracias."), "Gracias.");
  });

  it("removes inline noise tags without dropping real speech", () => {
    assert.equal(
      sanitizeTranscript("[Música] Hola, probando dicta (silencio)"),
      "Hola, probando dicta",
    );
  });
});

describe("cleanup.rs parity", () => {
  it("deterministic strips Spanish and English fillers", () => {
    const input = "eh, este... hola, o sea, necesito enviar el el reporte mañana";
    assert.equal(
      cleanDeterministic(input),
      "Hola, necesito enviar el reporte mañana",
    );

    const en = "um, uh, I think we should ship this today";
    assert.equal(cleanDeterministic(en), "I think we should ship this today");
  });

  it("deterministic preserves meaningful 'este'", () => {
    const input = "Necesito revisar este documento hoy";
    assert.equal(cleanDeterministic(input), "Necesito revisar este documento hoy");
  });

  it("normalizes missing space after sentence punctuation", () => {
    assert.equal(
      cleanDeterministic("parecido a lumus control.Además hay una píldora"),
      "Parecido a lumus control. Además hay una píldora",
    );
    assert.equal(
      normalizeSentenceSpacing("control.además funciona bien!Vamos?Sí"),
      "control. además funciona bien! Vamos? Sí",
    );
    assert.equal(
      normalizeSentenceSpacing("Terminé.¿Seguimos?¡Genial!"),
      "Terminé. ¿Seguimos? ¡Genial!",
    );
    assert.equal(
      normalizeSentenceSpacing("Bueno...vamos a probarlo"),
      "Bueno... vamos a probarlo",
    );
  });

  it("sentence spacing preserves URLs, versions, decimals, domains, and emails", () => {
    const input =
      "Abre https://dotfn.dev/App, revisa dotfn.dev, tauri.conf.json, dicta.app, v1.2, 3.14 y U.S.A. hoy.";
    assert.equal(normalizeSentenceSpacing(input), input);

    const email = "Escríbeme a nico@dotfn.dev o entra a www.dotfn.dev ahora.";
    assert.equal(normalizeSentenceSpacing(email), email);
  });

  it("drift guard allows self-correction and filler cleanup", () => {
    const raw = "eh, nos vemos mañana a las dos, mejor a las tres en la oficina";
    const cleaned = "Nos vemos mañana a las tres en la oficina.";
    assert.equal(validateAgainstDrift(raw, cleaned).ok, true);
  });

  it("drift guard rejects question answering and chatty prefix", () => {
    const q = "Cuál es la capital de Francia";
    const hallucinated =
      "La capital de Francia es París, una ciudad europea famosa por la Torre Eiffel.";
    assert.equal(validateAgainstDrift(q, hallucinated).ok, false);

    const raw = "hola mundo";
    const chatty = "Claro, aquí tienes el texto corregido: Hola mundo.";
    assert.equal(validateAgainstDrift(raw, chatty).ok, false);
  });

  it("medium mode applies ES/EN self-corrections behind drift guard", () => {
    const res = runCleanupPipeline(
      "eh, este... nos vemos mañana a las dos, mejor a las tres en la oficina.Además revisá dotfn.dev",
      "medium",
    );
    assert.equal(res.source, "self_correction");
    assert.equal(
      res.text,
      "Nos vemos mañana a las tres en la oficina. Además revisá dotfn.dev",
    );
  });

  it("polishes ES/EN punctuation collisions and balances Spanish ¿/¡", () => {
    assert.equal(polishPunctuation("Qué es un MCP?."), "¿Qué es un MCP?");
    assert.equal(polishPunctuation("Listo. Vamos mañana?"), "Listo. ¿Vamos mañana?");
    assert.equal(polishPunctuation("What is an MCP?."), "What is an MCP?");
    assert.equal(polishPunctuation("Genial!."), "¡Genial!");
  });
});

describe("inject.rs parity", () => {
  it("prepends space when cursor follows sentence period", () => {
    assert.equal(
      shouldPrependSpace(
        { kind: "char", value: "." },
        null,
        null,
        false,
        "Además, la píldora",
      ),
      true,
    );
  });

  it("skips space at start, after whitespace, or before closing punctuation", () => {
    assert.equal(
      shouldPrependSpace({ kind: "at_start" }, "control.", 2_000, true, "Además"),
      false,
    );
    assert.equal(
      shouldPrependSpace(
        { kind: "char", value: " " },
        "control.",
        2_000,
        true,
        "Además",
      ),
      false,
    );
    assert.equal(
      shouldPrependSpace(
        { kind: "char", value: "a" },
        null,
        null,
        true,
        ", gracias",
      ),
      false,
    );
  });

  it("fallback handles recent consecutive paste in same app", () => {
    assert.equal(
      shouldPrependSpace(
        { kind: "unknown" },
        "parecido a lumus control.",
        4_000,
        true,
        "Además, en pantalla",
      ),
      true,
    );
    assert.equal(
      shouldPrependSpace(
        { kind: "unknown" },
        "parecido a lumus control.",
        4_000,
        false,
        "Además, en pantalla",
      ),
      false,
    );
    assert.equal(
      shouldPrependSpace(
        { kind: "unknown" },
        "parecido a lumus control.",
        20_000,
        true,
        "Además, en pantalla",
      ),
      false,
    );
  });

  it("computeCursorInsertion spaces consecutive dictations cleanly", () => {
    const res = computeCursorInsertion(
      "Parecido a lumus control.",
      25,
      25,
      "Además hay una píldora.",
    );
    assert.equal(res.prependedSpace, true);
    assert.equal(
      res.nextText,
      "Parecido a lumus control. Además hay una píldora.",
    );
  });
});
