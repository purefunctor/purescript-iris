module Main where

class Render a where
  render :: a -> String

instance Render Int where
  render _ = "int"

instance Render Boolean where
  render _ = "boolean"

type Renderer a = { run :: a -> String }

renderers :: { solved :: Render Int => Renderer Int, general :: forall a. Render a => Renderer a }
renderers = { solved: { run: render }, general: { run: render } }

solved :: String
solved = renderers.solved.run 1

general :: Array String
general = [renderers.general.run 1, renderers.general.run true]
