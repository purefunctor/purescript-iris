-- @inline Data.Ord.lessThan never
-- @inline Data.Eq.eqInt.eq never
-- @inline Data.Eq.eqString.eq arity=2
-- @inline Data.Eq.notEq never
-- @inline Data.Ord.ordInt.compare arity=2
-- @inline Data.Ord.ordString never
-- @inline Data.Ord.max never
-- @inline Data.Ord.min never
-- @inline export ordAge.compare never
-- @inline applyBoth arity=3
module Override where

import Prelude

less :: Array Boolean
less = twice (<) 3 7
  where
  twice op x y = [ op x y, op y x ]

equal :: Int -> Boolean
equal = eq 3

newtype Age = Age Int

derive newtype instance eqAge :: Eq Age
derive newtype instance ordAge :: Ord Age

pick :: forall a. (a -> a -> Boolean) -> a -> a -> a
pick op x y = if op x y then x else y

older :: Age -> Age -> Age
older = pick (>)

first :: String -> String -> String
first = pick (<=)

matches :: String -> Boolean
matches = eq "iris"

above :: Int -> Boolean
above = (>) 1

applyBoth :: forall a b. (a -> a -> b) -> a -> a -> b
applyBoth op x y = op x y

different :: Number -> Number -> Array Boolean
different a b = [ applyBoth notEq a b ]

atLeast :: Int -> Int -> Boolean
atLeast x y = applyBoth (>=) x y

between :: (Int -> Int) -> Int -> Array Boolean
between f x =
  let over = (>) (f 1)
  in [ over x, over 3 ]

extrema :: Int -> Int -> Array Int
extrema x y = [ max x y, min x y ]
