module Main where

callee x = true
  where
  ignored = caller x

caller x = false
  where
  ignored = callee 1

callerFirst x = false
  where
  ignored = calleeSecond 1

calleeSecond x = true
  where
  ignored = callerFirst x
