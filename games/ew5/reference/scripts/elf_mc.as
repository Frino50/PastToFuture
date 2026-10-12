package
{
   import Game.System.GameObject.Character.Elf;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol565")]
   public dynamic class elf_mc extends Elf
   {
      
      public function elf_mc()
      {
         super();
         addFrameScript(24,this.frame25,48,this.frame49,99,this.frame100,120,this.frame121,131,this.frame132,141,this.frame142,160,this.frame161,215,this.frame216);
      }
      
      internal function frame25() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame49() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame100() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame121() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame132() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame142() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame161() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame216() : *
      {
         stop();
      }
   }
}

