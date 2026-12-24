module Main where

class Render a where
  render :: a -> String

instance Render Int where
  render _ = "int"

instance Render Boolean where
  render _ = "boolean"

constrained :: (forall a. Render a => a -> String) -> Int -> Array String
constrained function value = [function value, function true]

abstracted :: Array String
abstracted = render `constrained` 1
