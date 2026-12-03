Rails.application.routes.draw do
  root "home#show"
  get "hello" => "home#hello"

  resources :members, only: %i[index show create] do
    resources :payments, only: :create
  end
end
