export type ItemCardKind = 'weapon' | 'item' | 'enemy' | ''
export type ItemCardVariant = 'banner' | 'inventory'

export interface ItemCardSelectionAction {
  onSelect: () => void
  ariaLabel?: string
  selected?: boolean
  disabled?: boolean
  disabledReason?: string
}
