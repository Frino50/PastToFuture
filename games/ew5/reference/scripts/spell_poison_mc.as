package
{
   import Game.System.GameObject.Spell.SpellPoison;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4924")]
   public dynamic class spell_poison_mc extends SpellPoison
   {
      
      public function spell_poison_mc()
      {
         super();
         addFrameScript(43,this.frame44);
      }
      
      internal function frame44() : *
      {
         stop();
      }
   }
}

