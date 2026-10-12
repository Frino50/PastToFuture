package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Dragon extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Dragon()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         remove();
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:String = "unit", param6:String = "ally") : *
      {
         setup(this,param1,param2,param3,param4,param5,param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(isPaused() == false)
         {
            if(this.currentFrame == 85)
            {
               mGF.soundMgr.playSoundEffect("se_dragon",1);
            }
            if(this.currentFrame == 110 || this.currentFrame == 114 || this.currentFrame == 118)
            {
               if(setHitTest(this,this.boxHit,12,0.4,"stun",1.5,3,1.2))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.strikeEffect(clip.x - (Math.random() * 50 + 200),clip.y - 50,2,-1);
                  }
                  else
                  {
                     mGF.effectMgr.strikeEffect(clip.x + (Math.random() * 50 + 200),clip.y - 50,2,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_strike3",0.3);
               }
               mGF.soundMgr.playSoundEffect("hit_explode3",0.9);
            }
            update();
         }
         if(isEnableDestroy())
         {
            this.destroy();
         }
      }
   }
}

