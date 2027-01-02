-- @inline export children arity=1
-- @inline export visit arity=1
module Chain where

import Prelude

data Chain = End | Link Int Chain

children :: forall f. Applicative f => (Chain -> f Chain) -> Chain -> f Chain
children k = case _ of
  End -> pure End
  Link n rest -> Link n <$> k rest

visit :: forall m. Monad m => (Chain -> m Chain) -> Chain -> m Chain
visit k = k <=< go
  where
  go a = children (k <=< go) a
