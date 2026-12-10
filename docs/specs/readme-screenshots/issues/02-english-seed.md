# 02: An English seed

**What to build:** The seeder takes the language as an argument: `en` or `de`, default `de`. `./reseed.sh en` (and `./run.sh en` on an empty profile) writes the same profile shape with English content: Example Corp, Project Northern Lights, Waste collection, Anna Example, Ben Sample and the rest. Phone numbers keep the +41 79 000 00 0x pattern, e-mail addresses stay on `example.com` / `example.org`, the time zone stays `Europe/Zurich`. Without an argument nothing changes. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `tools/screenshot-profile/seeder/**`, `tools/screenshot-profile/reseed.sh`, `tools/screenshot-profile/run.sh`, `tools/screenshot-profile/README.md`, `tools/screenshot-profile/lib/fake_dav.py` (serves the seeded `profile/dav/news/rss.xml`, so a feed refresh keeps the seed language)

**Status:** done

- [x] A seeder test seeds in English and reads the profile back through the store API: English **Account** names, **Person**s, **CalendarSource**s, **UnifiedEvent**s, **Conversation**s, **Channel**s, **NewsFeed** items, Quick Links and **DraftProposal**s, and none of the German fixture names.
- [x] The English seed has the same counts per kind as the German one (11 **UnifiedEvent**s this week and so on). Tested on the seeder.
- [x] A seed without an argument is the German seed of ticket 01, unchanged. Tested on the seeder.
- [x] `./run.sh en` on an empty profile seeds in English; `./run.sh de` in German. The profile README documents the argument.
