package
{
   import Game.System.GameObject.Spell.SpellHeal;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4729")]
   public dynamic class spell_heal_mc extends SpellHeal
   {
      
      public function spell_heal_mc()
      {
         super();
         addFrameScript(54,this.frame55);
      }
      
      internal function frame55() : *
      {
         stop();
      }
   }
}

