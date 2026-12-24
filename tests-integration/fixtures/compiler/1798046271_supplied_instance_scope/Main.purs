module Main where

class Render a where
  render :: a -> String

instance Render Int where
  render _ = "int"

instance Render Boolean where
  render _ = "boolean"

class Secret where
  secret :: Int

data Box a = Box a

renderer :: forall a. Render a => { run :: a -> String }
renderer = { run: render }

both :: (forall a. Render a => a -> String) -> Int -> Array String
both function value = [function value, function true]

choose :: forall a. Render a => Int -> Int -> a -> String
choose _ _ = render

infixl 5 both as |>
infixl 6 choose as <+>

ignore :: (Secret => Int) -> Int -> Int
ignore _ value = value

add :: Int -> Int -> Int
add left _ = left

bind :: (Secret => Int) -> (forall a. Render a => a -> String) -> Array String
bind _ next = [next 1, next true]

map :: (forall a. Render a => a -> String) -> (Secret => Int) -> Box (Array String)
map function _ = Box [function 1, function true]

infixAccess :: Array String
infixAccess = renderer.run `both` 1

infixSecret :: Int
infixSecret = add secret 1 `ignore` 2

operatorBranch :: Array String
operatorBranch = 1 <+> 2 |> 3

doBlock :: Array String
doBlock = do
  value <- add secret 1
  let result = render value
  result

adoBlock :: Box (Array String)
adoBlock = ado
  value <- add secret 1
  let result = render value
  in result
