module Main where

import Prelude

import Data.Newtype (class Newtype)
import Data.Tuple (Tuple(..))
import Effect (Effect)
import Library (class Marker, class Tagged, compared, describe, emptyAlways, ignore, joined, joinedAlways, order, round, same, shown, shownAlways, shownEta, step, tag, unEta, useless)

sequence :: Effect Int -> (Int -> Effect Unit) -> Effect Unit
sequence action emit = step action \value -> ignore (emit (value + 1))

matches :: Int -> Int -> Int -> Boolean
matches x y z = same x y && same y z

flag :: Boolean -> String
flag value = describe value <> describe (not value)

records :: { value :: Int } -> { value :: Int } -> Ordering
records left right = order left right

ordered :: Int -> Number -> String -> String -> Array Ordering
ordered x y s t = [ compared x x, compared y 1.5, compared s t ]

rendered :: Array Int -> String
rendered xs = shown (joined xs xs) <> shownEta xs <> shownEta [ xs ]

unwrapped :: forall t. Newtype t Int => t -> Int
unwrapped t = unEta (round t)

tagged :: forall a. Tagged a => a -> String
tagged x = tag (useless x)

newtype Age = Age Int

derive instance Newtype Age _

data Label = Label

instance Marker Label

instance Tagged Label where
  tag Label = "label"

concrete :: Int -> Tuple Int String
concrete n = Tuple (unwrapped (Age n)) (tagged Label)

directed :: forall a. Show a => a -> Array Int -> Tuple String (Array Int)
directed x xs = Tuple (shownAlways [ x ]) (joinedAlways xs emptyAlways)
