"""Turns a report of vulkan.gpuinfo.org into a card for SKALD_AS, see docs/en/graphics-cards.md.

python scripts/card_from_report.py 54417.json --id 54417 --name "Intel(R) HD Graphics 620" --kind integrated \
    --device 0x5916 --driver "Intel Corporation 101.2145" --heap 4225878016:card --present IMMEDIATE,FIFO

54417.json comes from https://vulkan.gpuinfo.org/api/v3/getprofile.php?id=54417. The other values are missing in it and
stand on the page of the report.
"""

import argparse
import json
import re
import textwrap

LETTERS = {
    "SAMPLED_IMAGE": "S",
    "SAMPLED_IMAGE_FILTER_LINEAR": "L",
    "STORAGE_IMAGE": "W",
    "STORAGE_IMAGE_ATOMIC": "A",
    "COLOR_ATTACHMENT": "C",
    "COLOR_ATTACHMENT_BLEND": "B",
    "DEPTH_STENCIL_ATTACHMENT": "D",
}
LIMITS = [
    "maxPushConstantsSize",
    "maxImageDimension1D",
    "maxImageDimension2D",
    "maxImageDimension3D",
    "maxImageArrayLayers",
    "maxStorageBufferRange",
    "maxMemoryAllocationCount",
    "maxComputeWorkGroupInvocations",
    "maxComputeSharedMemorySize",
    "maxSamplerAnisotropy",
    "maxMemoryAllocationSize",
    "maxBufferSize",
    "maxPerSetDescriptors",
]
WORK = [("GRAPHICS", "graphics"), ("COMPUTE", "compute"), ("TRANSFER", "transfer")]


def snake(name):
    return re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", name).lower()


def merged(groups):
    out = {}
    for group in groups.values():
        for key, value in group.items():
            out.setdefault(key, value)
    return out


def names(key, items):
    text = ", ".join(json.dumps(i) for i in sorted(set(items)))
    lines = textwrap.wrap(text, 116, break_long_words=False, break_on_hyphens=False)
    return f"{key} = [\n" + "\n".join("  " + line for line in lines) + "\n]"


def letters(features):
    short = {f.removeprefix("VK_FORMAT_FEATURE_").removesuffix("_BIT") for f in features}
    return "".join(letter for name, letter in LETTERS.items() if name in short)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("profile")
    p.add_argument("--id", required=True)
    p.add_argument("--name", required=True)
    p.add_argument("--kind", required=True, choices=["integrated", "discrete"])
    p.add_argument("--driver", required=True)
    p.add_argument("--device", required=True)
    p.add_argument("--heap", action="append", required=True, help="BYTES:card or BYTES:main")
    p.add_argument("--present", required=True)
    a = p.parse_args()
    with open(a.profile, encoding="utf-8") as f:
        whole = json.load(f)
    card = whole["capabilities"]["device"]
    about = card["properties"]["VkPhysicalDeviceProperties"]
    facts = merged(card["properties"])
    known = {**facts, **about["limits"]}
    queues = []
    for q in card["queueFamiliesProperties"]:
        q = q["VkQueueFamilyProperties"]
        can = "+".join(word for flag, word in WORK if f"VK_QUEUE_{flag}_BIT" in q["queueFlags"])
        queues.append([q["queueCount"], can])
    heaps = [[int(size), where == "card"] for size, where in (h.split(":") for h in a.heap)]
    out = [
        f'source = "https://vulkan.gpuinfo.org/displayreport.php?id={a.id} (CC BY 4.0)"',
        f"name = {json.dumps(a.name)}",
        f"kind = {json.dumps(a.kind)}",
        f"vendor = {about['vendorID']:#06x}",
        f"device = {a.device}",
        f"driver = {json.dumps(a.driver)}",
        f"vulkan = {json.dumps(next(iter(whole['profiles'].values()))['api-version'])}",
        f"heaps = {json.dumps(heaps)}",
        f"queues = {json.dumps(queues)}",
        f"present = {json.dumps(a.present.split(','))}",
        f"subgroup = [{facts['minSubgroupSize']}, {facts['maxSubgroupSize']}]",
        f"least = {json.dumps(facts['filterMinmaxSingleComponentFormats'])}",
        f"group = {json.dumps(known['maxComputeWorkGroupSize'])}",
        names("extensions", card["extensions"]),
        names("features", (snake(k) for k, v in merged(card["features"]).items() if v is True)),
        "\n[limits]",
        *(f"{snake(k)} = {known[k]}" for k in LIMITS),
        "\n[formats]",
    ]
    for name, f in sorted(card["formats"].items()):
        can = letters(next(iter(f.values())).get("optimalTilingFeatures", []))
        if can:
            out.append(f'{name.removeprefix("VK_FORMAT_")} = "{can}"')
    print("\n".join(out))


if __name__ == "__main__":
    main()
