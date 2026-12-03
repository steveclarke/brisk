class Payment < ApplicationRecord
  belongs_to :member

  validates :amount_cents, numericality: { only_integer: true, greater_than: 0, less_than_or_equal_to: 10_000_000 }
end
