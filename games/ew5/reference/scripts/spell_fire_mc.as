package
{
   import Game.System.GameObject.Spell.SpellFire;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4859")]
   public dynamic class spell_fire_mc extends SpellFire
   {
      
      public function spell_fire_mc()
      {
         super();
         addFrameScript(60,this.frame61);
      }
      
      internal function frame61() : *
      {
         stop();
      }
   }
}

