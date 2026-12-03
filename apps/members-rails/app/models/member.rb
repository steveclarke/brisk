class Member < ApplicationRecord
  has_many :payments

  normalizes :name, with: ->(name) { name.strip }
  normalizes :email, with: ->(email) { email.strip.downcase }

  validates :name, presence: true, length: { maximum: 200 }
  validates :email, length: { maximum: 254 }, format: { with: /\A[^@\s]+@[^@\s]+\.[^@\s]+\z/ }

  # Records a payment and lowers the balance, holding a row lock so concurrent payments queue.
  def pay!(amount_cents)
    payment = payments.build(amount_cents:)
    payment.validate!
    with_lock do
      update!(balance_cents: balance_cents - payment.amount_cents)
      payment.save!
    end
    payment
  end
end
