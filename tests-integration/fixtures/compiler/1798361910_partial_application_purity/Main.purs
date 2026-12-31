-- @inline render never
-- @inline factory never
module Main where

import Prelude

import Library (collect, observe, pair)

partial :: Int -> Array Int
partial = pair 3

foreignPartial :: Int -> Array Int
foreignPartial = collect 4 5

strict :: Int -> Array Int
strict = collect (observe 7) 8

saturated :: Int
saturated = observe 9

mapped :: Int
mapped = (observe <$> observe) 11

shared :: Int
shared = let x = observe 13 in x + x

sharedPair :: { a :: Int -> Array Int, b :: Int -> Array Int }
sharedPair = let f = pair 17 in { a: f, b: f }

factory :: Int -> { run :: Int -> Int, value :: Int }
factory n = { run: \x -> n + x, value: observe n }

strictFields :: { run :: Int -> Int, value :: Int }
strictFields = factory 19

render :: forall a. Show a => a -> String
render value = "week: " <> show value

type Week =
  { mon :: Int, tue :: Int, wed :: Int, thu :: Int, fri :: Int, sat :: Int, sun :: Int }

describe :: Week -> String
describe = render
