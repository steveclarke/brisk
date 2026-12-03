class HomeController < ApplicationController
  def show
    render html: "<!doctype html><title>Members</title><h1>#{Member.count} members</h1>".html_safe
  end

  def hello
    render json: { hello: "world" }
  end
end
