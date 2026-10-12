package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class HeroDemon extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function HeroDemon()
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
            if(this.currentFrame == 60)
            {
               if(Math.random() < 0.3)
               {
                  mGF.soundMgr.playSoundEffect("voice_herodemon",1);
               }
            }
            if(this.currentFrame == 67)
            {
               if(setHitTest(this,this.boxHit,3,0.5,"stun",1,2,0.3))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.fatalEffect(clip.x - 60,clip.y - 40,1.5,-1);
                  }
                  else
                  {
                     mGF.effectMgr.fatalEffect(clip.x + 60,clip.y - 40,1.5,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_stab3",0.6);
               }
            }
            if(this.currentFrame == 119)
            {
               if(setHitTest(this,this.boxHit,5,1,"stun",1.5,6,0.8))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.fatalEffect(clip.x - 70,clip.y - 40,2,-1);
                  }
                  else
                  {
                     mGF.effectMgr.fatalEffect(clip.x + 70,clip.y - 40,2,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_stab",0.7);
               }
               mGF.soundMgr.playSoundEffect("hit_ground2",1);
            }
            if(this.currentFrame == 65)
            {
               mGF.soundMgr.playSoundEffect("se_swing3",0.5);
            }
            if(this.currentFrame == 117)
            {
               mGF.soundMgr.playSoundEffect("se_swing7",0.6);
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

