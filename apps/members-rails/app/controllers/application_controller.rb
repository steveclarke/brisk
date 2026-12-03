class ApplicationController < ActionController::API
  class BadRequest < StandardError; end
  class Invalid < StandardError; end

  rescue_from(BadRequest) { |e| render_error :bad_request, e.message }
  rescue_from(Invalid) { |e| render_error :unprocessable_content, e.message }
  rescue_from(ActionDispatch::Http::Parameters::ParseError) { |e| render_error :bad_request, "invalid JSON: #{e.message}" }
  rescue_from(ActionController::ParameterMissing) { |e| render_error :bad_request, e.message }
  rescue_from(ActiveRecord::RecordNotFound) { render_error :not_found, "not found" }
  rescue_from(ActiveRecord::RecordNotUnique) { render_error :conflict, "already exists" }
  rescue_from(ActiveRecord::RecordInvalid) { |e| render_error :unprocessable_content, e.record.errors.full_messages.to_sentence }

  private

  def render_error(status, message)
    render json: { error: message }, status:
  end

  def param_id(key = :id)
    Integer(params[key], exception: false) or raise BadRequest, "invalid :#{key} #{params[key].inspect}"
  end
end
