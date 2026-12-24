module Main where

class Render a where
  render :: a -> String

instance Render Int where
  render _ = "int"

rendered :: String
rendered =
  let
    renderer = render
      where
      unused = \value -> choose value
    choose = \continue -> if continue then renderer 1 else "end"
  in
    choose true

renderedByFirstUse :: String
renderedByFirstUse =
  let
    later = \continue -> if continue then earlier 1 else "end"
    earlier = render
      where
      unused = \value -> later value
  in
    later true
