# Waifu Prompter — AI dataset prompt library

Copy any complete prompt below into ChatGPT, Grok, Claude or another AI. Replace `[what you need]` with your own requirements or leave it blank. Save the resulting file, then open Data → Import → choose a unique filename → Save configuration. These are dataset generators, not preset generators.

## 1. Waifu styling

````text
Create a downloadable UTF-8 JSON file named `styler.json` for Waifu Prompter. If file creation is unavailable, return only the complete valid JSON, without Markdown fences or commentary, so I can save it as styler.json. This is a reusable dropdown dataset, not a single image prompt or character preset. All visual styles must be anime; use adult characters only. Respect my extra requirements unless they conflict with the schema.

Required schema (illustrative example; expand it for the requested theme):
{
  "appId": "com.waifuprompter.dataset",
  "schemaVersion": 1,
  "project": "Waifu Prompter",
  "version": 1,
  "prefix": "Create an anime illustration of an adult character",
  "separator": "; ",
  "suffix": "coherent anime composition",
  "negativePrompt": "blurry, distorted anatomy, extra fingers, watermark, text",
  "dropdowns": [
    {
      "id": "hair_color",
      "label": "Hair color",
      "category": "Appearance",
      "template": "{value}",
      "options": [
        {
          "label": "Silver",
          "value": "silver hair"
        },
        {
          "label": "Black",
          "value": "black hair"
        }
      ]
    }
  ]
}

Theme: Design a versatile adult female anime character styling dataset. Cover identity, hair, eyes, face, body silhouette, outfits, accessories, pose, expression, camera, rendering and lighting. Keep the character fully clothed and allow diverse adult aesthetics.

Rules: Keep the exact appId and integer schemaVersion. All prefix, separator, suffix, negativePrompt, labels, templates and option values must be strings. Use unique stable snake_case dropdown IDs, meaningful categories, and options as objects with label and value strings. Use {value} in each template; values should be self-contained English prompt fragments, not full prompts. Do not add a None option (the app supplies it). Use full_outfit, upper_outfit and lower_outfit IDs if offering these mutually exclusive outfit types. Avoid contradictory options across independent fields; use one dropdown for mutually exclusive choices. Aim for 20–35 useful dropdowns with 5–10 distinct options each, unless my requirements specify otherwise. Do not pad with redundant options. Prefix and suffix must not contradict selectable attributes. Keep negativePrompt relevant to anime image quality. Validate JSON syntax, unique IDs and all required fields before returning the file. No comments, trailing commas, placeholders or ellipses inside the output JSON.

Extra requirements:
[what you need]
````

## 2. Waifu scenery styling

````text
Create a downloadable UTF-8 JSON file named `styler.json` for Waifu Prompter. If file creation is unavailable, return only the complete valid JSON, without Markdown fences or commentary, so I can save it as styler.json. This is a reusable dropdown dataset, not a single image prompt or character preset. All visual styles must be anime; use adult characters only. Respect my extra requirements unless they conflict with the schema.

Required schema (illustrative example; expand it for the requested theme):
{
  "appId": "com.waifuprompter.dataset",
  "schemaVersion": 1,
  "project": "Waifu Prompter",
  "version": 1,
  "prefix": "Create an anime illustration of an adult character",
  "separator": "; ",
  "suffix": "coherent anime composition",
  "negativePrompt": "blurry, distorted anatomy, extra fingers, watermark, text",
  "dropdowns": [
    {
      "id": "hair_color",
      "label": "Hair color",
      "category": "Appearance",
      "template": "{value}",
      "options": [
        {
          "label": "Silver",
          "value": "silver hair"
        },
        {
          "label": "Black",
          "value": "black hair"
        }
      ]
    }
  ]
}

Theme: Design an adult female anime character dataset emphasizing scenery and visual storytelling: location, season, time, weather, background depth, props, color palette, atmosphere, lighting, framing and character styling. Keep the character central and fully clothed.

Rules: Keep the exact appId and integer schemaVersion. All prefix, separator, suffix, negativePrompt, labels, templates and option values must be strings. Use unique stable snake_case dropdown IDs, meaningful categories, and options as objects with label and value strings. Use {value} in each template; values should be self-contained English prompt fragments, not full prompts. Do not add a None option (the app supplies it). Use full_outfit, upper_outfit and lower_outfit IDs if offering these mutually exclusive outfit types. Avoid contradictory options across independent fields; use one dropdown for mutually exclusive choices. Aim for 20–35 useful dropdowns with 5–10 distinct options each, unless my requirements specify otherwise. Do not pad with redundant options. Prefix and suffix must not contradict selectable attributes. Keep negativePrompt relevant to anime image quality. Validate JSON syntax, unique IDs and all required fields before returning the file. No comments, trailing commas, placeholders or ellipses inside the output JSON.

Extra requirements:
[what you need]
````

## 3. Fictional character designer

````text
Create a downloadable UTF-8 JSON file named `styler.json` for Waifu Prompter. If file creation is unavailable, return only the complete valid JSON, without Markdown fences or commentary, so I can save it as styler.json. This is a reusable dropdown dataset, not a single image prompt or character preset. All visual styles must be anime; use adult characters only. Respect my extra requirements unless they conflict with the schema.

Required schema (illustrative example; expand it for the requested theme):
{
  "appId": "com.waifuprompter.dataset",
  "schemaVersion": 1,
  "project": "Waifu Prompter",
  "version": 1,
  "prefix": "Create an anime illustration of an adult character",
  "separator": "; ",
  "suffix": "coherent anime composition",
  "negativePrompt": "blurry, distorted anatomy, extra fingers, watermark, text",
  "dropdowns": [
    {
      "id": "hair_color",
      "label": "Hair color",
      "category": "Appearance",
      "template": "{value}",
      "options": [
        {
          "label": "Silver",
          "value": "silver hair"
        },
        {
          "label": "Black",
          "value": "black hair"
        }
      ]
    }
  ]
}

Theme: Design an original adult anime fictional character creator across genders and fantasy, science-fiction and contemporary genres. Cover role, species or fantasy ancestry, silhouette, face, hair, costume, accessories, powers as visual effects, expression, pose and composition. Avoid fixed gender in the prefix and avoid copying existing characters.

Rules: Keep the exact appId and integer schemaVersion. All prefix, separator, suffix, negativePrompt, labels, templates and option values must be strings. Use unique stable snake_case dropdown IDs, meaningful categories, and options as objects with label and value strings. Use {value} in each template; values should be self-contained English prompt fragments, not full prompts. Do not add a None option (the app supplies it). Use full_outfit, upper_outfit and lower_outfit IDs if offering these mutually exclusive outfit types. Avoid contradictory options across independent fields; use one dropdown for mutually exclusive choices. Aim for 20–35 useful dropdowns with 5–10 distinct options each, unless my requirements specify otherwise. Do not pad with redundant options. Prefix and suffix must not contradict selectable attributes. Keep negativePrompt relevant to anime image quality. Validate JSON syntax, unique IDs and all required fields before returning the file. No comments, trailing commas, placeholders or ellipses inside the output JSON.

Extra requirements:
[what you need]
````

## 4. Environment with waifu

````text
Create a downloadable UTF-8 JSON file named `styler.json` for Waifu Prompter. If file creation is unavailable, return only the complete valid JSON, without Markdown fences or commentary, so I can save it as styler.json. This is a reusable dropdown dataset, not a single image prompt or character preset. All visual styles must be anime; use adult characters only. Respect my extra requirements unless they conflict with the schema.

Required schema (illustrative example; expand it for the requested theme):
{
  "appId": "com.waifuprompter.dataset",
  "schemaVersion": 1,
  "project": "Waifu Prompter",
  "version": 1,
  "prefix": "Create an anime illustration of an adult character",
  "separator": "; ",
  "suffix": "coherent anime composition",
  "negativePrompt": "blurry, distorted anatomy, extra fingers, watermark, text",
  "dropdowns": [
    {
      "id": "hair_color",
      "label": "Hair color",
      "category": "Appearance",
      "template": "{value}",
      "options": [
        {
          "label": "Silver",
          "value": "silver hair"
        },
        {
          "label": "Black",
          "value": "black hair"
        }
      ]
    }
  ]
}

Theme: Design an environment-first anime illustration dataset featuring a fully clothed adult female character. Prioritize architecture, landscape, interior layout, foreground, midground, background, scale, weather, environmental storytelling, character placement, interaction, lighting and camera. Keep scene options independently composable.

Rules: Keep the exact appId and integer schemaVersion. All prefix, separator, suffix, negativePrompt, labels, templates and option values must be strings. Use unique stable snake_case dropdown IDs, meaningful categories, and options as objects with label and value strings. Use {value} in each template; values should be self-contained English prompt fragments, not full prompts. Do not add a None option (the app supplies it). Use full_outfit, upper_outfit and lower_outfit IDs if offering these mutually exclusive outfit types. Avoid contradictory options across independent fields; use one dropdown for mutually exclusive choices. Aim for 20–35 useful dropdowns with 5–10 distinct options each, unless my requirements specify otherwise. Do not pad with redundant options. Prefix and suffix must not contradict selectable attributes. Keep negativePrompt relevant to anime image quality. Validate JSON syntax, unique IDs and all required fields before returning the file. No comments, trailing commas, placeholders or ellipses inside the output JSON.

Extra requirements:
[what you need]
````

## 5. Haifu — male character styling

````text
Create a downloadable UTF-8 JSON file named `styler.json` for Waifu Prompter. If file creation is unavailable, return only the complete valid JSON, without Markdown fences or commentary, so I can save it as styler.json. This is a reusable dropdown dataset, not a single image prompt or character preset. All visual styles must be anime; use adult characters only. Respect my extra requirements unless they conflict with the schema.

Required schema (illustrative example; expand it for the requested theme):
{
  "appId": "com.waifuprompter.dataset",
  "schemaVersion": 1,
  "project": "Waifu Prompter",
  "version": 1,
  "prefix": "Create an anime illustration of an adult character",
  "separator": "; ",
  "suffix": "coherent anime composition",
  "negativePrompt": "blurry, distorted anatomy, extra fingers, watermark, text",
  "dropdowns": [
    {
      "id": "hair_color",
      "label": "Hair color",
      "category": "Appearance",
      "template": "{value}",
      "options": [
        {
          "label": "Silver",
          "value": "silver hair"
        },
        {
          "label": "Black",
          "value": "black hair"
        }
      ]
    }
  ]
}

Theme: Design a versatile adult male anime character styling dataset. Cover adult age ranges, archetype, face, hair, eyes, build, facial hair, wardrobe, accessories, pose, expression, camera and rendering. Use an adult male anime prefix and avoid contradictory gender or age defaults.

Rules: Keep the exact appId and integer schemaVersion. All prefix, separator, suffix, negativePrompt, labels, templates and option values must be strings. Use unique stable snake_case dropdown IDs, meaningful categories, and options as objects with label and value strings. Use {value} in each template; values should be self-contained English prompt fragments, not full prompts. Do not add a None option (the app supplies it). Use full_outfit, upper_outfit and lower_outfit IDs if offering these mutually exclusive outfit types. Avoid contradictory options across independent fields; use one dropdown for mutually exclusive choices. Aim for 20–35 useful dropdowns with 5–10 distinct options each, unless my requirements specify otherwise. Do not pad with redundant options. Prefix and suffix must not contradict selectable attributes. Keep negativePrompt relevant to anime image quality. Validate JSON syntax, unique IDs and all required fields before returning the file. No comments, trailing commas, placeholders or ellipses inside the output JSON.

Extra requirements:
[what you need]
````


## 6. Edit any existing styling dataset

Attach your existing `styling.json` (or any Waifu Prompter dataset JSON) with this prompt.

````text
Edit the attached Waifu Prompter styling dataset and create a downloadable UTF-8 JSON file named styling.json. Return the entire updated dataset, not a patch, preset, or image prompt. If file creation is unavailable, return only complete raw valid JSON without Markdown fences. If the source file is missing, ask for it instead of inventing a replacement.

Use the original file as the source of truth. Preserve its anime theme, metadata, dropdown order, stable IDs, categories, templates, option labels and values unless explicitly requested to change them. Do not regenerate unrelated fields. Preserve unchanged option label/value pairs for existing presets and selections.

Apply the additions and removals below precisely. Add options to appropriate existing dropdowns before creating new ones. Remove only requested options or fields. Avoid duplicate IDs and options. Ask for clarification if requests conflict. Blank placeholders mean no changes of that type.

Compatibility: appId must be "com.waifuprompter.dataset", schemaVersion must be integer 1, prefix, separator, suffix and negativePrompt must be strings, and dropdowns must be an array. Each dropdown must have a unique nonempty string id, string label, string template and options array of objects with string label and value. Optional category must be a string. Use {value} in new templates. Preserve full_outfit, upper_outfit and lower_outfit IDs for mutually exclusive outfit handling. Do not add None options. Keep new visual options anime-specific and adult character styling where applicable. Preserve unknown metadata. For a legacy Waifu Prompter dataset with project "Waifu Prompter" and no appId, add the required appId and schemaVersion. If the source is not a compatible dataset, ask before converting it.

Validate the entire output against these rules. No comments, trailing commas, ellipses or unfilled placeholders in the output JSON.

What to add:
[what you need to add]

What to remove:
[what you need to remove]
````
