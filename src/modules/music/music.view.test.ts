/// <reference types="bun" />
import { expect, test } from "bun:test";
import type { TrackInfo } from "./music.types";
import { describeTrack, folderName, formatLength } from "./music.view";

const track: TrackInfo = {
  title: "Rain",
  artist: "Someone",
  album: null,
  extension: "mp3",
  durationSeconds: 65,
};

test("formatLength shows hours only when needed", () => {
  expect(formatLength(65)).toBe("1:05");
  expect(formatLength(3725)).toBe("1:02:05");
  expect(formatLength(null)).toBe("");
});

test("describeTrack skips missing details", () => {
  expect(describeTrack(track)).toBe("Rain\nSomeone · MP3 · 1:05");
  expect(describeTrack(track, { artist: false })).toBe("Rain\nMP3 · 1:05");
});

test("folderName takes the last part of a path", () => {
  expect(folderName("/music/Focus/")).toBe("Focus");
  expect(folderName("C:\\Music\\Focus")).toBe("Focus");
});
