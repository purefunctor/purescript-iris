module Main where

import Prelude

import Data.Generic.Rep (class Generic, from, to)

data Shape a = Empty | Point a | Line a a | Named { name :: String } | Full

derive instance Generic (Shape a) _

roundtrip :: Shape Int -> Shape Int
roundtrip value = to (from value)

describe :: Shape Int -> String
describe = case _ of
  Empty -> "Empty"
  Point x -> "Point " <> show x
  Line x y -> "Line " <> show x <> " " <> show y
  Named record -> "Named " <> record.name
  Full -> "Full"

observed :: Array String
observed = map (describe <<< roundtrip) [ Empty, Point 1, Line 2 3, Named { name: "line" }, Full ]
