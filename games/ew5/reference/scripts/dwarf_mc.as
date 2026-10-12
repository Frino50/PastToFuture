package
{
   import Game.System.GameObject.Character.Dwarf;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol70")]
   public dynamic class dwarf_mc extends Dwarf
   {
      
      public function dwarf_mc()
      {
         super();
         addFrameScript(39,this.frame40,89,this.frame90,146,this.frame147,167,this.frame168,177,this.frame178,187,this.frame188,207,this.frame208,236,this.frame237);
      }
      
      internal function frame40() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame90() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame147() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame168() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame178() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame188() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame208() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame237() : *
      {
         stop();
      }
   }
}

