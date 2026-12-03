# The members API from apps/members-sqlite, in Sinatra on SQLite: the same routes, SQL, validation
# and {"error": ...} responses as app.rb, with SQLite set up the way brisk::sqlite::connect does.
require "sinatra/base"
require "json"
require "sqlite3"
require "connection_pool"

class MembersApp < Sinatra::Base
  set :show_exceptions, false
  set :raise_errors, false
  set :host_authorization, permitted_hosts: []

  # One pool per Puma worker, one connection per thread, opened after the fork.
  DB = ConnectionPool.new(size: Integer(ENV.fetch("THREADS", 5))) do
    path = ENV.fetch("DATABASE_URL").delete_prefix("sqlite:")
    SQLite3::Database.new(path, results_as_hash: true).tap do |db|
      db.execute("pragma journal_mode = wal")
      db.execute("pragma synchronous = normal")
      db.execute("pragma foreign_keys = on")
      # Waits up to 5s for the write lock, releasing Ruby's lock while waiting (as Rails 8 does).
      db.busy_handler_timeout = 5000
      db.instance_variable_set(:@prepared, {})
    end
  end

  # Runs a statement, preparing it once per connection, as sqlx does on the Rust side.
  def self.sql(db, statement, params = [])
    prepared = db.instance_variable_get(:@prepared)
    (prepared[statement] ||= db.prepare(statement)).execute(params).to_a
  end

  MEMBER = "id, name, email, balance_cents, created_at"
  EMAIL = /\A[^@\s]+@[^@\s]+\.[^@\s]+\z/

  class Invalid < StandardError
    attr_reader :status
    def initialize(status, message)
      @status = status
      super(message)
    end
  end

  before { content_type :json }

  get "/" do
    content_type :html
    count = DB.with { |db| MembersApp.sql(db, "select count(*) as count from members").first["count"] }
    "<!doctype html><title>Members</title><h1>#{count} members</h1>"
  end

  get "/hello" do
    JSON.generate(hello: "world")
  end

  get "/members" do
    limit = Integer(params.fetch("limit", 20), exception: false)
    raise Invalid.new(422, "limit must be 1 to 100, got #{params[:limit]}") unless limit&.between?(1, 100)
    rows = DB.with do |db|
      MembersApp.sql(db, "select #{MEMBER} from members order by id desc limit ?", [limit])
    end
    JSON.generate(rows)
  end

  get "/members/:id" do
    id = param_id
    row = DB.with { |db| MembersApp.sql(db, "select #{MEMBER} from members where id = ?", [id]).first }
    halt 404, JSON.generate(error: "not found") unless row
    JSON.generate(row)
  end

  post "/members" do
    input = json_body
    name = input["name"].to_s.strip
    email = input["email"].to_s.strip.downcase
    raise Invalid.new(422, "name is required") if name.empty?
    raise Invalid.new(422, "name is over 200 characters") if name.length > 200
    raise Invalid.new(422, "invalid email #{input["email"].inspect}") unless email.length <= 254 && email.match?(EMAIL)

    row = DB.with do |db|
      MembersApp.sql(db, "insert into members (name, email) values (?, ?) returning #{MEMBER}", [name, email]).first
    end
    status 201
    JSON.generate(row)
  end

  post "/members/:id/payments" do
    member_id = param_id
    amount = json_body["amount_cents"]
    unless amount.is_a?(Integer) && amount.between?(1, 10_000_000)
      raise Invalid.new(422, "amount_cents must be 1 to 10000000, got #{amount.inspect}")
    end

    receipt = DB.with do |db|
      db.transaction do
        updated = MembersApp.sql(db,
          "update members set balance_cents = balance_cents - ? where id = ? returning balance_cents",
          [amount, member_id]
        ).first
        raise Invalid.new(404, "not found") unless updated
        payment_id = MembersApp.sql(db,
          "insert into payments (member_id, amount_cents) values (?, ?) returning id",
          [member_id, amount]
        ).first["id"]
        { payment_id:, member_id:, amount_cents: amount, balance_cents: updated["balance_cents"] }
      end
    end
    status 201
    JSON.generate(receipt)
  end

  not_found { JSON.generate(error: "not found") }

  error(Invalid) { |e| halt e.status, JSON.generate(error: e.message) }
  error(SQLite3::ConstraintException) do |e|
    halt 409, JSON.generate(error: "already exists") if e.message.start_with?("UNIQUE")
    halt 422, JSON.generate(error: e.message)
  end
  error(StandardError) do |e|
    warn "members-sinatra: internal error: #{e.class}: #{e.message}"
    halt 500, JSON.generate(error: "internal server error")
  end

  private

  def param_id
    Integer(params[:id], exception: false) or raise Invalid.new(400, "invalid :id #{params[:id].inspect}")
  end

  def json_body
    request.body.rewind if request.body.respond_to?(:rewind)
    JSON.parse(request.body.read)
  rescue JSON::ParserError => e
    raise Invalid.new(400, "invalid JSON: #{e.message}")
  end
end
