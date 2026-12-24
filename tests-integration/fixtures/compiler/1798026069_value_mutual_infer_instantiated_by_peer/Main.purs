module Main where

callee x = true
  where
  ignored = caller x

caller x = false
  where
  ignored = callee 1

first x = false
  where
  ignored = second 1

second x = true
  where
  ignored = first x
