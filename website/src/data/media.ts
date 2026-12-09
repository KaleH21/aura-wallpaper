import type { ImageMetadata } from 'astro'
import violet from '../assets/wallpapers/violet-divide.webp'
import emerald from '../assets/wallpapers/emerald-tide.webp'
import ember from '../assets/wallpapers/ember-horizon.webp'
import glacier from '../assets/wallpapers/glacier-quiet.webp'
import lantern from '../assets/wallpapers/paper-lantern.webp'
import moonlit from '../assets/wallpapers/moonlit-save.webp'
import umbra from '../assets/wallpapers/umbra-orbit.webp'
import afterHours from '../assets/wallpapers/after-hours.webp'
import fold from '../assets/wallpapers/violet-fold.webp'

export const wallpapers = [
  {
    image: violet,
    name: 'Violet Divide',
    category: 'landscape',
    alt: {
      en: 'Layered violet ridges under a dark sky',
      vi: 'Các rặng núi tím xếp lớp dưới bầu trời tối',
    },
  },
  {
    image: emerald,
    name: 'Emerald Tide',
    category: 'nature',
    alt: {
      en: 'Emerald hills silhouetted under a teal glow',
      vi: 'Những ngọn đồi xanh ngọc dưới ánh sáng xanh lục',
    },
  },
  {
    image: ember,
    name: 'Ember Horizon',
    category: 'minimal',
    alt: {
      en: 'Warm bands of deep red and ember orange',
      vi: 'Các lớp địa hình đỏ thẫm và cam ấm',
    },
  },
  {
    image: glacier,
    name: 'Glacier Quiet',
    category: 'landscape',
    alt: {
      en: 'Blue mountain ridges under a glacier-blue sky',
      vi: 'Các rặng núi xanh dưới bầu trời màu băng',
    },
  },
  {
    image: lantern,
    name: 'Paper Lantern',
    category: 'anime',
    alt: {
      en: 'A lit paper lantern on a lakeside pier at dusk',
      vi: 'Đèn lồng giấy sáng trên cầu gỗ ven hồ lúc chạng vạng',
    },
  },
  {
    image: moonlit,
    name: 'Moonlit Save',
    category: 'pixel',
    alt: {
      en: 'A small observatory in a pixel-art woodland',
      vi: 'Đài quan sát nhỏ trong khu rừng vẽ bằng pixel',
    },
  },
  {
    image: umbra,
    name: 'Umbra Orbit',
    category: 'space',
    alt: {
      en: 'A ringed planet silhouetted above a lavender sunrise',
      vi: 'Hành tinh có vành đai in bóng trên đường chân trời tím nhạt',
    },
  },
  {
    image: afterHours,
    name: 'After Hours',
    category: 'cyberpunk',
    alt: {
      en: 'A violet-lit elevated railway station in the rain',
      vi: 'Ga tàu trên cao dưới mưa và ánh đèn tím',
    },
  },
  {
    image: fold,
    name: 'Violet Fold',
    category: 'abstract',
    alt: {
      en: 'A sculptural fold in lavender satin',
      vi: 'Dải satin tím nhạt uốn thành nếp gấp',
    },
  },
] as const

const captures = import.meta.glob<{ default: ImageMetadata }>(
  '../assets/screenshots/*.webp',
  { eager: true },
)
export const screenshot = (name: string) =>
  captures[`../assets/screenshots/${name}.webp`]?.default
