module Main where

class Config where
  config :: { size :: Int, nested :: { depth :: Int } }

instance Config where
  config = { size: 1, nested: { depth: 2 } }

class Render a where
  render :: a -> String

instance Render Int where
  render _ = "int"

instance Render Boolean where
  render _ = "boolean"

renderer :: forall a. Render a => { run :: a -> String }
renderer = { run: render }

size :: Int
size = config.size

depth :: Int
depth = (config).nested.depth

solved :: String
solved = renderer.run 1

given :: forall a. Render a => a -> String
given value = renderer.run value

inferred value = renderer.run value
