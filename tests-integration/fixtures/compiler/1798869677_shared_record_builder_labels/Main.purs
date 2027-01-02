module Main where

import Prelude

import Record.Builder (build, modify)
import Type.Proxy (Proxy(..))

type Color = { red :: Int, green :: Int, blue :: Int }

adjust :: (Int -> Int) -> (Int -> Int) -> (Int -> Int) -> Color -> Color
adjust decode transform encode color = build
  ( modify (Proxy :: _ "red") decode
      >>> modify (Proxy :: _ "green") decode
      >>> modify (Proxy :: _ "blue") decode
      >>> modify (Proxy :: _ "red") transform
      >>> modify (Proxy :: _ "green") transform
      >>> modify (Proxy :: _ "blue") transform
      >>> modify (Proxy :: _ "red") encode
      >>> modify (Proxy :: _ "green") encode
      >>> modify (Proxy :: _ "blue") encode
  )
  color
