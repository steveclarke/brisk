class PaymentsController < ApplicationController
  def create
    member = Member.find(param_id(:member_id))
    payment = member.pay!(params[:amount_cents])
    render json: {
      payment_id: payment.id, member_id: member.id,
      amount_cents: payment.amount_cents, balance_cents: member.balance_cents
    }, status: :created
  end
end
