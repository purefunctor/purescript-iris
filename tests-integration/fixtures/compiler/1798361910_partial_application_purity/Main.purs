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
