# The members-and-dues API from apps/members-rust, in Sinatra, with the same routes, the same SQL,
# the same validation and the same {"error": ...} responses, so the benchmark compares frameworks.
require "sinatra/base"
require "json"
require "pg"
require "connection_pool"

# libpq's GSSAPI probe crashes forked Puma workers on macOS; nothing here uses Kerberos.
ENV["PGGSSENCMODE"] ||= "disable"

class MembersApp < Sinatra::Base
  set :show_exceptions, false
  set :raise_errors, false
  set :host_authorization, permitted_hosts: []

  # One pool per Puma worker, one connection per thread.
  DB = ConnectionPool.new(size: Integer(ENV.fetch("THREADS", 5))) do
    PG.connect(ENV.fetch("DATABASE_URL")).tap do |conn|
      conn.type_map_for_results = PG::BasicTypeMapForResults.new(conn)
      conn.instance_variable_set(:@prepared, {})
    end
  end

  # Runs a statement, preparing it once per connection, as sqlx does on the Rust side.
  def self.sql(db, statement, params = [])
    prepared = db.instance_variable_get(:@prepared)
    name = prepared[statement] ||= "s#{prepared.size}".tap { |n| db.prepare(n, statement) }
    db.exec_prepared(name, params)
  end

  MEMBER = "id, name, email, balance_cents, created_at::text as created_at"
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
    count = DB.with { |db| MembersApp.sql(db, "select count(*) from members").getvalue(0, 0) }
    "<!doctype html><title>Members</title><h1>#{count} members</h1>"
  end

  get "/hello" do
    JSON.generate(hello: "world")
  end

  get "/members" do
    limit = Integer(params.fetch("limit", 20), exception: false)
    raise Invalid.new(422, "limit must be 1 to 100, got #{params[:limit]}") unless limit&.between?(1, 100)
    rows = DB.with do |db|
      MembersApp.sql(db, "select #{MEMBER} from members order by id desc limit $1", [limit]).to_a
    end
    JSON.generate(rows)
  end

  get "/members/:id" do
    id = param_id
    row = DB.with { |db| MembersApp.sql(db, "select #{MEMBER} from members where id = $1", [id]).first }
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
      MembersApp.sql(db, "insert into members (name, email) values ($1, $2) returning #{MEMBER}", [name, email]).first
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
          "update members set balance_cents = balance_cents - $2 where id = $1 returning balance_cents",
          [member_id, amount]
        ).first
        raise Invalid.new(404, "not found") unless updated
        payment_id = MembersApp.sql(db,
          "insert into payments (member_id, amount_cents) values ($1, $2) returning id",
          [member_id, amount]
        ).getvalue(0, 0)
        { payment_id:, member_id:, amount_cents: amount, balance_cents: updated["balance_cents"] }
      end
    end
    status 201
    JSON.generate(receipt)
  end

  not_found { JSON.generate(error: "not found") }

  error(Invalid) { |e| halt e.status, JSON.generate(error: e.message) }
  error(PG::UniqueViolation) { halt 409, JSON.generate(error: "already exists") }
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
