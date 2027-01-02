module Main where

import Prelude

import Record.Builder (build, modify)
import Type.Proxy (Proxy(..))

type Point = { x :: Int, y :: Int }

transform :: (Int -> Int) -> (Int -> Int) -> Point -> Point
transform f g point = build
  (modify (Proxy :: _ "x")
    ( f <<< g <<< f <<< g <<< f <<< g <<< f <<< g
        <<< f <<< g <<< f <<< g <<< f <<< g <<< f <<< g
    ))
  point
