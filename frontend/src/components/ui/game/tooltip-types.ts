import type { ItemIconLayers } from './item-icon'

export interface ItemTooltipObtainWay {
  id?: string
  name: string
  iconUrl?: string
  href?: string
}

export interface ItemTooltipItem extends ItemIconLayers {
  name: string
  rarity: number
  category?: string
  usage?: string
  description?: string
  href?: string
  obtainWays?: readonly ItemTooltipObtainWay[]
  noObtainWayHint?: string
}
