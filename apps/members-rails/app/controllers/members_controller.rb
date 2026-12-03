class MembersController < ApplicationController
  def index
    limit = Integer(params.fetch(:limit, 20), exception: false)
    raise Invalid, "limit must be 1 to 100, got #{params[:limit]}" unless limit&.between?(1, 100)
    render json: Member.order(id: :desc).limit(limit)
  end

  def show
    render json: Member.find(param_id)
  end

  def create
    render json: Member.create!(params.expect(member: [ :name, :email ])), status: :created
  end
end
