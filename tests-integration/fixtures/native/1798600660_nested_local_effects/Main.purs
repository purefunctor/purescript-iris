module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

import Effect.Ref as Ref

main :: Effect Unit
main = do
  counter <- Ref.new 0
  let a0 = Ref.modify_ (_ + 1) counter
  let a1 = do
        a0
        a0
  let a2 = do
        a1
        a1
  let a3 = do
        a2
        a2
  let a4 = do
        a3
        a3
  let a5 = do
        a4
        a4
  let a6 = do
        a5
        a5
  let a7 = do
        a6
        a6
  let a8 = do
        a7
        a7
  let a9 = do
        a8
        a8
  let a10 = do
        a9
        a9
  let a11 = do
        a10
        a10
  let a12 = do
        a11
        a11
  a12
  value <- Ref.read counter
  log (show value)
  steps <- Ref.new 0
  let b0 step = Ref.modify_ (_ + step) steps
  let b1 step = do
        b0 step
        b0 (step + 1)
  let b2 step = do
        b1 step
        b1 (step + 1)
  let b3 step = do
        b2 step
        b2 (step + 1)
  let b4 step = do
        b3 step
        b3 (step + 1)
  let b5 step = do
        b4 step
        b4 (step + 1)
  let b6 step = do
        b5 step
        b5 (step + 1)
  let b7 step = do
        b6 step
        b6 (step + 1)
  let b8 step = do
        b7 step
        b7 (step + 1)
  let b9 step = do
        b8 step
        b8 (step + 1)
  let b10 step = do
        b9 step
        b9 (step + 1)
  let b11 step = do
        b10 step
        b10 (step + 1)
  let b12 step = do
        b11 step
        b11 (step + 1)
  b12 1
  total <- Ref.read steps
  log (show total)
