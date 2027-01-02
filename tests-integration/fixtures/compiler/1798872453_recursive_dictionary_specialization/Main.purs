-- @inline export rewriteM arity=1
module Main where

import Prelude

import Data.Identity (Identity(..))
import Safe.Coerce (coerce)

data Tree = Leaf Int | Fork Tree Tree

rewriteM :: forall m. Monad m => (Tree -> m Tree) -> Tree -> m Tree
rewriteM k = k <=< go
  where
  go = case _ of
    Leaf n -> pure (Leaf n)
    Fork l r -> Fork <$> (k <=< go) l <*> (k <=< go) r

rewrite :: (Tree -> Tree) -> Tree -> Tree
rewrite = coerce (rewriteM :: _ -> _ -> Identity _)
